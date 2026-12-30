//! The playlist track header menu, opened by a long press (or secondary click) on a track header, in sections (Tag 15):
//! column 0 `Track`, `Group` and `View`, column 1 `Channel` and the items of the channel's primary track kind. Every
//! delete is red and the last of its section. The app carries the items out (`app/tracks.rs`).

use crate::icons::IconId;
use crate::song::{ChannelKind, LaneKind, Song};
use crate::ui::popup::PopupItem;

/// The menu's items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackOp {
    /// `Show Tracks` / `Hide tracks`.
    ToggleZip,
    ChannelSettings,
    CloneChannel,
    InsertChannel,
    DeleteTrack,
    DeleteChannel,
    /// `Import MIDI Tracks`: a MIDI file into the channel, or through the MIDI import dialog.
    ImportMidi,
    /// `Save as MIDI`: the channel alone as a MIDI file.
    SaveMidi,
    /// `Burn Notes to Track`: the channel's notes as its note effects play them, on a new notes track.
    BurnNotes,
    /// `Freeze track` / `Unfreeze track`: the channel played as audio, its rack at rest ([`crate::song::freeze`]).
    Freeze,
    /// A track of the primary track's kind.
    AddTrack,
    /// The `Drumsets` picker over `My Drumsets`, whose pick replaces the channel's kit.
    LoadDrumset,
    /// The `Save Drumset` dialog, writing the channel's kit to `My Drumsets`.
    SaveDrumset,
    AddStepSeqTrack,
    AddNotesTrack,
    /// `Add MIDI CC track…`: the MIDI CC picker, whose pick is an automation lane of that CC on the channel.
    AddCcTrack,
    /// `Add Pitch Bend track`: an automation lane of the channel's Pitch Bend (#59).
    AddPitchTrack,
    /// Disabled: resyncing the audio clips is not implemented.
    SyncAllSamples,
    /// `Hide track` / `Show track` (Honeydew's own): this track hidden ([`crate::song::Lane::hidden`]) or shown again.
    ToggleHidden,
    /// `Collapse` / `Expand` (Honeydew's own, #83): this track's row thin ([`crate::song::Lane::collapsed`]) or full.
    ToggleCollapsed,
    /// `Collapse all` / `Expand all` (Honeydew's own, #100): every track of the song collapsed or expanded.
    CollapseAll,
    ExpandAll,
    /// `Add to <group>`: the channel joins group number `n` of [`Song::groups`].
    AddToGroup(usize),
    /// `New group from track`: a group of this channel alone.
    NewGroup,
    /// `Remove from <group>`.
    LeaveGroup,
    /// `Fold group` / `Unfold group`, on the group's header.
    FoldGroup,
    /// `Ungroup`: the members stay, the group's bus goes.
    Ungroup,
    /// `Delete group and tracks`.
    DeleteGroup,
    /// `Show hidden tracks` / `Hide hidden tracks`: Settings `Show hidden tracks`.
    ToggleShowHidden,
    /// `Unhide all`: every hidden track visible again.
    UnhideAll,
}

impl TrackOp {
    /// The icon of its key on the sheet ([`crate::ui::sheet::actions`]).
    pub fn icon(self) -> IconId {
        use TrackOp::*;
        match self {
            ToggleZip | ToggleHidden | ToggleShowHidden => IconId::Hide,
            UnhideAll => IconId::Tracks,
            ToggleCollapsed | CollapseAll => IconId::Collapse,
            ExpandAll => IconId::Expand,
            ChannelSettings => IconId::KeyboardSettings,
            CloneChannel => IconId::PatternClip,
            InsertChannel | AddTrack => IconId::AddLarge,
            DeleteTrack | DeleteChannel | DeleteGroup | LeaveGroup => IconId::Close,
            ImportMidi | LoadDrumset => IconId::Import,
            SaveMidi | SaveDrumset => IconId::Download,
            BurnNotes => IconId::Piano,
            Freeze => IconId::Freeze,
            AddStepSeqTrack => IconId::StepSeq,
            AddNotesTrack => IconId::Piano,
            AddCcTrack => IconId::Knob,
            AddPitchTrack => IconId::GraphLane,
            SyncAllSamples => IconId::AudioClip,
            AddToGroup(_) | NewGroup | Ungroup => IconId::Routing,
            FoldGroup => IconId::ChevronDown,
        }
    }
}

/// The menu's `items` ([`track_menu`]) as the sheet shows them (owner's design): what is done to the track as a whole,
/// then its notes and lanes, with shorter names. Every item is there; the red ones are the last of their group.
pub fn sheet_items(items: Vec<PopupItem<TrackOp>>) -> Vec<PopupItem<TrackOp>> {
    use TrackOp::*;
    // (group, place in it, shorter name).
    let place = |op: TrackOp| -> (usize, usize, Option<&'static str>) {
        match op {
            ChannelSettings => (0, 0, Some("Settings")),
            CloneChannel => (0, 1, Some("Clone")),
            InsertChannel => (0, 2, Some("Insert above")),
            Freeze => (0, 3, None),
            FoldGroup => (0, 3, None),
            Ungroup => (0, 4, None),
            NewGroup => (0, 5, Some("New group")),
            AddToGroup(_) => (0, 6, None),
            LeaveGroup => (0, 7, None),
            ToggleCollapsed => (0, 8, None),
            CollapseAll => (0, 9, None),
            ExpandAll => (0, 10, None),
            ToggleHidden => (0, 11, None),
            ToggleShowHidden => (0, 12, None),
            UnhideAll => (0, 13, None),
            DeleteGroup => (0, 14, None),
            DeleteChannel => (0, 15, Some("Delete")),
            AddTrack => (1, 0, None),
            AddStepSeqTrack => (1, 1, None),
            AddNotesTrack => (1, 2, None),
            AddCcTrack => (1, 3, Some("Add MIDI CC")),
            AddPitchTrack => (1, 4, Some("Add pitch bend")),
            BurnNotes => (1, 5, Some("Burn notes")),
            LoadDrumset => (1, 6, None),
            SaveDrumset => (1, 7, None),
            ImportMidi => (1, 8, Some("Import MIDI")),
            SaveMidi => (1, 9, None),
            SyncAllSamples => (1, 10, None),
            ToggleZip => (1, 11, None),
            DeleteTrack => (1, 12, Some("Delete lane")),
        }
    };
    let mut picks: Vec<_> = (items.into_iter())
        .filter_map(|item| Some((place(item.id?), item)))
        .collect();
    picks.sort_by_key(|&((group, at, _), _)| (group, at));
    let mut out = Vec::new();
    for (group, name) in ["Track", "Notes and lanes"].into_iter().enumerate() {
        out.push(PopupItem::header(group, 0, name));
        let of = picks.iter().filter(|((g, ..), _)| *g == group);
        out.extend((1..).zip(of).map(|(row, ((.., name), item))| PopupItem {
            col: group,
            row,
            label: name.map_or_else(|| item.label.clone(), Into::into),
            ..item.clone()
        }));
    }
    out
}

/// The menu for track `lane` of channel `channel`. The primary track is the channel's lane 0.
/// - Column 0, `Track`: `Show Tracks` while the sub-tracks are hidden, else `Hide tracks` (enabled with more than one
///   track); `Collapse` / `Expand`; Honeydew's `Hide track` / `Show track` (a hidden track shows with `Show hidden
///   tracks`); `Delete Track` (red), enabled when the channel has more than one track of the primary's kind or this
///   track's kind differs from it. `Group`, except on the master and on an FX channel that is no group's bus: on a
///   group's header `Fold group`, `Ungroup` and `Delete group and tracks` (red); on any other channel `Add to <group>`
///   for each group it is not in, `Remove from <group>` and `New group from track`. `View`: `Show hidden tracks (n)` and
///   `Unhide all` while a track is hidden, `Collapse all` while a track of the song is not collapsed, `Expand all`
///   while one is (#100).
/// - Column 1, `Channel`: `Channel Settings`; `Clone Channel` and `Insert Channel` (not on the master); `Delete Channel`
///   (red, not on the master), last (#68). Then, for generator channels only (not the master, not an FX channel), a
///   section named by the primary track's kind: notes `Import MIDI Tracks`, `Save as MIDI`, `Burn Notes to Track`,
///   `Add Track`, `Add MIDI CC track…`, `Add Pitch Bend track` (issues #19, #59); audio `Add Track`, `Sync All Samples`
///   (disabled, see [`TrackOp`]), `Add Pitch Bend track`; drums `Load Drumset`, `Save Drumset`, `Add StepSeq Track`,
///   `Add Notes Track`, `Save as MIDI`, `Add MIDI CC track…`, `Add Pitch Bend track`.
///
/// Empty when there is no such track.
pub fn track_menu(song: &Song, channel: usize, lane: usize) -> Vec<PopupItem<TrackOp>> {
    use TrackOp::*;
    let Some(ch) = song.channels.get(channel) else {
        return Vec::new();
    };
    let (Some(primary), Some(this)) = (ch.lanes.first(), ch.lanes.get(lane)) else {
        return Vec::new();
    };
    let primary = primary.kind;
    let master = ch.kind == ChannelKind::Master;
    let of_primary = ch.lanes.iter().filter(|l| l.kind == primary).count();
    let collapsed =
        |c: bool| (song.channels.iter()).any(|ch| ch.lanes.iter().any(|l| l.collapsed == c));
    let hidden = (song.channels.iter())
        .flat_map(|c| &c.lanes)
        .filter(|l| l.hidden)
        .count();
    let zip = if ch.zipped {
        "Show Tracks"
    } else {
        "Hide tracks"
    };
    // (op, label, enabled, red) per section, in order.
    type Entry = (TrackOp, String, bool, bool);
    let e = |op, label: &str, enabled| -> Entry { (op, label.to_owned(), enabled, false) };
    let red = |op, label: &str, enabled| -> Entry { (op, label.to_owned(), enabled, true) };
    let mut track: Vec<Entry> = vec![e(ToggleZip, zip, ch.lanes.len() > 1)];
    track.push(match this.collapsed {
        true => e(ToggleCollapsed, "Expand", true),
        false => e(ToggleCollapsed, "Collapse", true),
    });
    track.push(match this.hidden {
        true => e(ToggleHidden, "Show track", true),
        false => e(ToggleHidden, "Hide track", true),
    });
    track.push(red(
        DeleteTrack,
        "Delete Track",
        of_primary > 1 || this.kind != primary,
    ));
    // Groups: a header's own, or the join / leave items of any other channel that may be grouped.
    let mut group: Vec<Entry> = Vec::new();
    if let Some(g) = song.group_of_bus(ch.id) {
        let folded = song.groups[g].folded;
        let fold = if folded { "Unfold group" } else { "Fold group" };
        group.push(e(FoldGroup, fold, true));
        group.push(e(Ungroup, "Ungroup", true));
        group.push(red(DeleteGroup, "Delete group and tracks", true));
    } else if song.can_be_grouped(channel) {
        let own = song.group_of_member(ch.id);
        let name = |g: usize| {
            let bus = song.groups[g].bus;
            (song.channels.iter())
                .find(|c| c.id == bus)
                .map_or_else(String::new, |c| c.name.clone())
        };
        for g in (0..song.groups.len()).filter(|&g| Some(g) != own) {
            group.push(e(AddToGroup(g), &format!("Add to {}", name(g)), true));
        }
        if let Some(g) = own {
            group.push(e(LeaveGroup, &format!("Remove from {}", name(g)), true));
        }
        group.push(e(NewGroup, "New group from track", true));
    }
    let mut view: Vec<Entry> = Vec::new();
    if hidden > 0 {
        let label = format!("Show hidden tracks ({hidden})");
        view.push(e(ToggleShowHidden, &label, true));
        view.push(e(UnhideAll, "Unhide all", true));
    }
    if collapsed(false) {
        view.push(e(CollapseAll, "Collapse all", true));
    }
    if collapsed(true) {
        view.push(e(ExpandAll, "Expand all", true));
    }
    let mut channel_items: Vec<Entry> = vec![e(ChannelSettings, "Channel Settings", true)];
    if !master {
        channel_items.push(e(CloneChannel, "Clone Channel", true));
        channel_items.push(e(InsertChannel, "Insert Channel", true));
        channel_items.push(red(DeleteChannel, "Delete Channel", true));
    }
    let generator = !matches!(ch.kind, ChannelKind::Master | ChannelKind::EffectTrack);
    let (kind_title, kind_items): (&str, &[(TrackOp, &str, bool)]) = match primary {
        _ if !generator => ("", &[]),
        LaneKind::Notes => (
            "Notes",
            &[
                (ImportMidi, "Import MIDI Tracks", true),
                (SaveMidi, "Save as MIDI", true),
                (BurnNotes, "Burn Notes to Track", true),
                (AddTrack, "Add Track", true),
                (AddCcTrack, "Add MIDI CC track…", true),
                (AddPitchTrack, "Add Pitch Bend track", true),
            ],
        ),
        LaneKind::Audio => (
            "Audio",
            &[
                (AddTrack, "Add Track", true),
                (SyncAllSamples, "Sync All Samples", false),
                (AddPitchTrack, "Add Pitch Bend track", true),
            ],
        ),
        LaneKind::Drums => (
            "Drums",
            &[
                (LoadDrumset, "Load Drumset", true),
                (SaveDrumset, "Save Drumset", true),
                (AddStepSeqTrack, "Add StepSeq Track", true),
                (AddNotesTrack, "Add Notes Track", true),
                (SaveMidi, "Save as MIDI", true),
                (AddCcTrack, "Add MIDI CC track…", true),
                (AddPitchTrack, "Add Pitch Bend track", true),
            ],
        ),
        LaneKind::Automation => ("", &[]),
    };
    let kind: Vec<Entry> = kind_items.iter().map(|&(op, l, on)| e(op, l, on)).collect();
    let mut items = Vec::new();
    let mut section = |col: usize, row: &mut usize, title: &str, entries: Vec<Entry>| {
        if entries.is_empty() {
            return;
        }
        items.push(PopupItem {
            section: true,
            ..PopupItem::header(col, *row, title.to_owned())
        });
        *row += 1;
        for (op, label, enabled, danger) in entries {
            items.push(PopupItem {
                disabled: !enabled,
                danger,
                ..PopupItem::new(op, col, *row, label)
            });
            *row += 1;
        }
    };
    let mut row = 0;
    section(0, &mut row, "Track", track);
    section(0, &mut row, "Group", group);
    section(0, &mut row, "View", view);
    let mut row = 0;
    section(1, &mut row, "Channel", channel_items);
    section(1, &mut row, kind_title, kind);
    let freeze = match ch.rack.frozen.is_some() {
        true => e(Freeze, "Unfreeze", true),
        false => e(Freeze, "Freeze track", ch.freezes()),
    };
    section(
        1,
        &mut row,
        "Audio",
        if generator { vec![freeze] } else { Vec::new() },
    );
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sheet has every function the menu has, each once, off where the menu's is off.
    #[test]
    fn the_sheet_loses_none_of_the_menus_functions() {
        let (_, bytes) = crate::content::demo_songs().remove(0);
        let song = crate::flm::read(&bytes).unwrap();
        for channel in 0..song.channels.len() {
            for lane in 0..song.channels[channel].lanes.len() {
                let ops = |items: &[PopupItem<TrackOp>]| {
                    let mut ops: Vec<String> = (items.iter())
                        .filter_map(|i| Some(format!("{:?} {}", i.id?, i.disabled)))
                        .collect();
                    ops.sort();
                    ops
                };
                let menu = track_menu(&song, channel, lane);
                let sheet = sheet_items(menu.clone());
                assert!(!menu.is_empty());
                assert_eq!(ops(&menu), ops(&sheet), "channel {channel} lane {lane}");
            }
        }
    }
}
