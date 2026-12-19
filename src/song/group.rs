//! Track groups (Honeydew's own, Tag 15): a group is an Effect channel, its bus, that the group's member channels
//! output to instead of the master (their first `SEND` to the master is retargeted to it), so a group has a real
//! submix: the bus' Level, Pan, Mute, `Solo`, rack and sends. In the playlist the bus' row is the group's header
//! (name, fold arrow, submix level) and the members' rows follow it, always together, under a bracket in the bus'
//! colour. A file keeps each group in an `HDGr` (`flm::write`), which FL Studio Mobile skips as an unknown chunk: it
//! then sees an Effect channel the members send to, which is what the routing is. The audio never reads the groups.
//!
//! The members' order is their order in the playlist. Every edit that moves a channel ends in
//! [`Song::normalize_groups`], which drops what is gone and gathers each group's members right below its bus.

use super::{ChannelKind, SendState, Song, output_bus};

/// One track group.
#[derive(Clone, Debug, PartialEq)]
pub struct TrackGroup {
    /// The bus: the id of an Effect channel, which is the group's header row.
    pub bus: i32,
    /// The member channels' ids, never the master or an Effect channel, in no other group.
    pub members: Vec<i32>,
    /// The members' rows are folded away: the header row stands alone.
    pub folded: bool,
}

impl Song {
    /// The index in [`Song::groups`] of the group whose bus is channel id `bus`.
    pub fn group_of_bus(&self, bus: i32) -> Option<usize> {
        self.groups.iter().position(|g| g.bus == bus)
    }

    /// The index in [`Song::groups`] of the group channel id `member` belongs to.
    pub fn group_of_member(&self, member: i32) -> Option<usize> {
        (self.groups.iter()).position(|g| g.members.contains(&member))
    }

    /// The channel index of channel id `id`.
    pub fn index_of(&self, id: i32) -> Option<usize> {
        self.channels.iter().position(|c| c.id == id)
    }

    /// Whether channel index `index` may be a group's member: a generator or an audio channel, not the master and not
    /// an Effect channel (those are buses).
    pub fn can_be_grouped(&self, index: usize) -> bool {
        index != 0
            && self
                .channels
                .get(index)
                .is_some_and(|c| c.kind != ChannelKind::EffectTrack)
    }

    /// A new group of the channels `members` (indices, none grouped yet): an Effect channel `Group N` becomes its bus,
    /// right where the first member is in the playlist, and the members follow it in their playlist order. Returns the
    /// group's index; `None` for no member that can be grouped, or once the channel ids are used up.
    pub fn create_group(&mut self, members: &[usize]) -> Option<usize> {
        let ids: Vec<i32> = (self.playlist().into_iter())
            .filter(|c| members.contains(c) && self.can_be_grouped(*c))
            .map(|c| self.channels[c].id)
            .filter(|&id| self.group_of_member(id).is_none())
            .collect();
        let first = self.index_of(*ids.first()?)?;
        let at = self.insert_channel(first, ChannelKind::EffectTrack)?;
        let bus = self.channels[at].id;
        let name = self.free_name("Group");
        self.channels[at].name = name;
        self.groups.push(TrackGroup {
            bus,
            members: Vec::new(),
            folded: false,
        });
        let group = self.groups.len() - 1;
        for id in ids {
            self.join_group(group, id);
        }
        self.normalize_groups();
        Some(group)
    }

    /// Channel id `member` joins group `group` (it leaves its own first): its first `SEND` to the master now goes to the
    /// bus, keeping its Enable and Level; one that has none gets a send to the bus. Not an Effect channel or the master.
    pub fn join_group(&mut self, group: usize, member: i32) {
        let Some(bus) = self.groups.get(group).map(|g| g.bus) else {
            return;
        };
        let Some(index) = self.index_of(member).filter(|&i| self.can_be_grouped(i)) else {
            return;
        };
        self.leave_group(member);
        let buses = self.send_buses();
        let sends = &mut self.channels[index].file.sends;
        match sends.iter_mut().find(|s| s.target_channel_id == 0) {
            Some(send) => send.target_channel_id = bus,
            None => sends.push(SendState {
                target_channel_id: bus,
                ..SendState::default()
            }),
        }
        self.channels[index].output_bus = output_bus(&self.channels[index].file.sends, &buses);
        self.groups[group].members.push(member);
    }

    /// Channel id `member` leaves its group, if it has one: its send to the bus goes back to the master (dropped where
    /// one to the master exists already).
    pub fn leave_group(&mut self, member: i32) {
        let Some(group) = self.group_of_member(member) else {
            return;
        };
        let bus = self.groups[group].bus;
        self.groups[group].members.retain(|&m| m != member);
        let Some(index) = self.index_of(member) else {
            return;
        };
        let buses = self.send_buses();
        let sends = &mut self.channels[index].file.sends;
        if sends.iter().any(|s| s.target_channel_id == 0) {
            sends.retain(|s| s.target_channel_id != bus);
        } else if let Some(send) = sends.iter_mut().find(|s| s.target_channel_id == bus) {
            send.target_channel_id = 0;
        }
        self.channels[index].output_bus = output_bus(&self.channels[index].file.sends, &buses);
    }

    /// Dissolves group `group`: the members output to the master again and the bus channel goes (the tracks stay).
    pub fn ungroup(&mut self, group: usize) {
        let Some(g) = self.groups.get(group).cloned() else {
            return;
        };
        for member in g.members {
            self.leave_group(member);
        }
        self.groups.remove(group);
        if let Some(bus) = self.index_of(g.bus) {
            self.delete_channel(bus);
        }
        self.normalize_groups();
    }

    /// Deletes group `group` with its member channels and its bus.
    pub fn delete_group(&mut self, group: usize) {
        let Some(g) = self.groups.get(group).cloned() else {
            return;
        };
        let mut ids = g.members;
        ids.push(g.bus);
        self.groups.remove(group);
        for id in ids {
            if let Some(i) = self.index_of(id) {
                self.delete_channel(i);
            }
        }
        self.normalize_groups();
    }

    /// Makes the groups hold their invariants: a group whose bus is gone is dissolved (its members route to the master
    /// again), members that are gone, the master, buses, repeated or in an earlier group already are dropped, and each
    /// group's members stand in the playlist right below its bus, in their playlist order.
    pub fn normalize_groups(&mut self) {
        if self.groups.is_empty() {
            return;
        }
        let ids: Vec<i32> = self.channels.iter().map(|c| c.id).collect();
        let dead: Vec<usize> = (self.groups.iter().enumerate())
            .filter(|(_, g)| {
                !self
                    .channels
                    .iter()
                    .any(|c| c.id == g.bus && c.kind == ChannelKind::EffectTrack)
            })
            .map(|(i, _)| i)
            .collect();
        for &group in dead.iter().rev() {
            let g = self.groups.remove(group);
            for member in g.members {
                self.reroute_to_master(member, g.bus);
            }
        }
        let mut taken: Vec<i32> = Vec::new();
        for g in &mut self.groups {
            g.members.retain(|m| {
                let ok = ids.contains(m) && *m != 0 && !taken.contains(m);
                if ok {
                    taken.push(*m);
                }
                ok
            });
        }
        let order = self.playlist();
        let mut next = Vec::with_capacity(order.len());
        for &c in &order {
            let id = self.channels[c].id;
            if taken.contains(&id) {
                continue;
            }
            next.push(c);
            if let Some(g) = self.group_of_bus(id) {
                let members = &self.groups[g].members;
                next.extend(
                    order
                        .iter()
                        .copied()
                        .filter(|&m| members.contains(&self.channels[m].id)),
                );
            }
        }
        if next.len() == order.len() {
            self.set_playlist(&next);
        }
    }

    /// After channel `dragged` (an id) was dropped somewhere new in the playlist: it joins the group it stands inside
    /// (between its header and its last member), and leaves its own once a channel that is no member stands between
    /// it and the header. A group's own bus drags the group: its members follow it.
    pub fn regroup_after_move(&mut self, dragged: i32) {
        if self.group_of_bus(dragged).is_none() {
            let order: Vec<i32> = (self.playlist().into_iter())
                .map(|c| self.channels[c].id)
                .collect();
            let pos = |id: i32| order.iter().position(|&o| o == id);
            let p = pos(dragged);
            let own = self.group_of_member(dragged);
            let target = (0..self.groups.len()).find(|&g| {
                let group = &self.groups[g];
                let (Some(h), Some(p)) = (pos(group.bus), p) else {
                    return false;
                };
                let others = group.members.iter().filter(|&&m| m != dragged);
                let last = others.filter_map(|&m| pos(m)).max();
                if own == Some(g) {
                    // A member stays while only members stand between it and the header.
                    p > h
                        && order[h + 1..=p]
                            .iter()
                            .all(|id| *id == dragged || group.members.contains(id))
                } else {
                    // A stranger joins by standing between two of the group's rows.
                    last.is_some_and(|last| p > h && p < last)
                }
            });
            match (own, target) {
                (Some(a), Some(b)) if a == b => {}
                (_, Some(g)) => self.join_group(g, dragged),
                (Some(_), None) => self.leave_group(dragged),
                (None, None) => {}
            }
        }
        self.normalize_groups();
    }

    /// A channel whose group is gone sends to the master again (`bus` was its group's bus).
    fn reroute_to_master(&mut self, member: i32, bus: i32) {
        let Some(index) = self.index_of(member) else {
            return;
        };
        let buses = self.send_buses();
        let sends = &mut self.channels[index].file.sends;
        if sends.iter().any(|s| s.target_channel_id == 0) {
            sends.retain(|s| s.target_channel_id != bus);
        } else if let Some(send) = sends.iter_mut().find(|s| s.target_channel_id == bus) {
            send.target_channel_id = 0;
        }
        self.channels[index].output_bus = output_bus(&self.channels[index].file.sends, &buses);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::{PPQ, SynthKind};

    fn song(n: usize) -> Song {
        let mut song = Song::default();
        for _ in 0..n {
            song.add_channel(ChannelKind::Synth(SynthKind::MiniSynth));
        }
        song
    }

    /// The channel ids in playlist order, the master left out.
    fn order(song: &Song) -> Vec<i32> {
        (song.playlist().into_iter())
            .filter(|&c| c != 0)
            .map(|c| song.channels[c].id)
            .collect()
    }

    fn target(song: &Song, id: i32) -> Vec<i32> {
        let c = song.channels.iter().find(|c| c.id == id).unwrap();
        c.file.sends.iter().map(|s| s.target_channel_id).collect()
    }

    #[test]
    fn a_new_group_has_a_bus_the_members_output_to_and_stand_below_it() {
        let mut song = song(4);
        let ids: Vec<i32> = song.channels.iter().skip(1).map(|c| c.id).collect();
        let group = song.create_group(&[3, 1]).unwrap();
        let g = &song.groups[group];
        // The members in their playlist order, not the order asked.
        assert_eq!(g.members, [ids[0], ids[2]]);
        let bus = g.bus;
        let bus_channel = song.channels.iter().find(|c| c.id == bus).unwrap();
        assert_eq!(bus_channel.kind, ChannelKind::EffectTrack);
        assert!(bus_channel.name.starts_with("Group"));
        // Bus first, then its members, then the channel that was not grouped.
        assert_eq!(order(&song), [bus, ids[0], ids[2], ids[1], ids[3]]);
        assert_eq!(target(&song, ids[0]), [bus]);
        assert_eq!(target(&song, ids[2]), [bus]);
        assert_eq!(target(&song, ids[1]), [0]);
        assert_eq!(target(&song, bus), [0]);
        let member = song.channels.iter().find(|c| c.id == ids[0]).unwrap();
        assert_eq!(member.output_bus, bus_channel.bus_id);
    }

    #[test]
    fn leaving_a_group_routes_back_to_the_master_and_ungrouping_removes_the_bus() {
        let mut song = song(3);
        let ids: Vec<i32> = song.channels.iter().skip(1).map(|c| c.id).collect();
        let group = song.create_group(&[1, 2]).unwrap();
        let bus = song.groups[group].bus;
        song.leave_group(ids[0]);
        assert_eq!(target(&song, ids[0]), [0]);
        assert_eq!(song.groups[group].members, [ids[1]]);
        song.ungroup(group);
        assert!(song.groups.is_empty());
        assert!(song.channels.iter().all(|c| c.id != bus));
        assert_eq!(target(&song, ids[1]), [0]);
        assert_eq!(song.channels.len(), 4);
    }

    #[test]
    fn deleting_a_bus_channel_dissolves_its_group_and_the_members_play_to_the_master() {
        let mut song = song(2);
        let ids: Vec<i32> = song.channels.iter().skip(1).map(|c| c.id).collect();
        let group = song.create_group(&[1, 2]).unwrap();
        let bus = song.index_of(song.groups[group].bus).unwrap();
        song.delete_channel(bus);
        song.normalize_groups();
        assert!(song.groups.is_empty());
        assert_eq!(target(&song, ids[0]), [0]);
        assert_eq!(target(&song, ids[1]), [0]);
    }

    #[test]
    fn a_channel_that_moves_into_a_group_joins_it_and_normalizing_keeps_members_together() {
        let mut song = song(4);
        let ids: Vec<i32> = song.channels.iter().skip(1).map(|c| c.id).collect();
        let group = song.create_group(&[1, 2]).unwrap();
        // The master is still channel 0; a member far away is gathered back below the bus.
        song.join_group(group, ids[3]);
        song.normalize_groups();
        let bus = song.groups[group].bus;
        assert_eq!(order(&song)[..4], [bus, ids[0], ids[1], ids[3]]);
        // A second group may not claim a member of the first.
        let other = song.create_group(&[1]).unwrap_or(usize::MAX);
        assert_eq!(other, usize::MAX);
    }

    #[test]
    fn a_dropped_channel_joins_a_group_it_stands_inside_and_leaves_one_it_left() {
        let mut song = song(4);
        let ids: Vec<i32> = song.channels.iter().skip(1).map(|c| c.id).collect();
        let group = song.create_group(&[1, 2]).unwrap();
        let bus = song.groups[group].bus;
        let idx = |song: &Song, id: i32| song.index_of(id).unwrap();
        // The playlist is now: bus, a, b, c, d. Drop `c` between `a` and `b`.
        let master = 0;
        let order = vec![
            idx(&song, bus),
            idx(&song, ids[0]),
            idx(&song, ids[2]),
            idx(&song, ids[1]),
            idx(&song, ids[3]),
        ];
        let mut full = vec![master];
        full.extend(order);
        assert!(song.set_playlist(&full));
        song.regroup_after_move(ids[2]);
        assert_eq!(
            song.groups[group].members,
            [ids[0], ids[1], ids[2]].map(|i| i)
        );
        assert_eq!(target(&song, ids[2]), [bus]);
        // Now drag `b` below `d`: a stranger stands between it and the header, so it leaves.
        let mut order: Vec<usize> = song.playlist();
        let b = idx(&song, ids[1]);
        order.retain(|&c| c != b);
        order.push(b);
        assert!(song.set_playlist(&order));
        song.regroup_after_move(ids[1]);
        assert!(!song.groups[group].members.contains(&ids[1]));
        assert_eq!(target(&song, ids[1]), [0]);
    }

    #[test]
    fn groups_are_saved_apart_and_a_song_with_none_writes_as_before() {
        let mut song = song(3);
        let before = crate::flm::write(&song).unwrap();
        assert!(!before.windows(4).any(|w| w == b"HDGr"));
        let group = song.create_group(&[1, 2]).unwrap();
        song.groups[group].folded = true;
        let bytes = crate::flm::write(&song).unwrap();
        assert_eq!(bytes.windows(4).filter(|w| *w == b"HDGr").count(), 1);
        let read = crate::flm::read(&bytes).unwrap();
        assert_eq!(read.groups, song.groups);
        assert_eq!(order(&read), order(&song));
        // Without groups the file is as before (the bus stays as an Effect channel).
        let mut plain = read;
        plain.groups.clear();
        assert!(
            !crate::flm::write(&plain)
                .unwrap()
                .windows(4)
                .any(|w| w == b"HDGr")
        );
        let _ = PPQ;
    }
}
