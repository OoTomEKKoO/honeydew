//! One-sentence help for a control (owner's wish): shown under the value while a knob or slider is held. First by the
//! module and the param's name (the modules whose names mean something of their own), then by the name alone (the names
//! most modules share: Mix, Attack, Cutoff …). A control with no entry shows no help. The sentences are German, like
//! the owner's talk with the app; the names stay as the specs have them.

use honeydew_audio::{dual_filter, fm_mod, mseg, ott, trance_gate};

/// The help for the param called `name` of the module of type `type_id`, if there is some.
pub fn param_help(type_id: u16, name: &str) -> Option<&'static str> {
    own(type_id, name).or_else(|| shared(name))
}

fn own(type_id: u16, name: &str) -> Option<&'static str> {
    let text = match (type_id, name) {
        (ott::OTT, "Depth") => "Gesamtstärke von UP und DOWN: 0 lässt den Klang unberührt.",
        (ott::OTT, "Time") => "Geschwindigkeit: links schnell und hart, rechts langsam und weich.",
        (ott::OTT, "In") => "Pegel vor dem Effekt: lauter hinein heißt stärker komprimiert.",
        (ott::OTT, "Up") => "Hebt leise Stellen an (grün): macht den Klang dicht und präsent.",
        (ott::OTT, "Down") => "Drückt laute Stellen herunter (orange): zähmt Spitzen.",
        (ott::OTT, "Low") => "Lautstärke des Bassbands (unter 88 Hz) nach der Kompression.",
        (ott::OTT, "Mid") => "Lautstärke des Mittenbands (88 Hz bis 2,5 kHz) nach der Kompression.",
        (ott::OTT, "High") => "Lautstärke des Höhenbands (über 2,5 kHz) nach der Kompression.",
        (mseg::RANDOM, "Rate") => "Wie schnell neue Zufallswerte gewählt werden.",
        (mseg::RANDOM, "Chaos") => "Wie stark die Werte springen: wenig bleibt nah am Vorigen.",
        (mseg::RANDOM, "Steps") => {
            "Wie viele Werte sich wiederholen, bevor das Muster von vorn beginnt."
        }
        (mseg::RANDOM, "Shape") => "Form zwischen den Werten: eckig oder weich.",
        (fm_mod::FM_MOD, "Anti-Alias") => "Mehr Oversampling gegen Zischen, braucht mehr CPU.",
        (trance_gate::TRANCE_GATE, "Steps") => "Länge des Musters, bis 32 Steps.",
        (trance_gate::TRANCE_GATE, "Attack") => "Wie schnell das Gate sich öffnet.",
        (trance_gate::TRANCE_GATE, "Release") => "Wie schnell das Gate sich schließt.",
        (trance_gate::TRANCE_GATE, "Depth") => "Wie tief die Lücken sind: 100 % ist ganz still.",
        (trance_gate::TRANCE_GATE, "Density") => "Wie viele Steps ein Zufallsmuster einschaltet.",
        (trance_gate::TRANCE_GATE, "Swing") => "Hält jeden zweiten Step zurück: shuffle-Gefühl.",
        (dual_filter::DUAL_FILTER, "Link") => "Koppelt beide Filter, damit sie zusammen laufen.",
        _ => return None,
    };
    Some(text)
}

fn shared(name: &str) -> Option<&'static str> {
    let key = name.to_ascii_lowercase();
    let text = match key.as_str() {
        "mix" => "Mischung aus trockenem und bearbeitetem Klang.",
        "post gain" => "Lautstärke des Moduls nach dem Effekt.",
        "pan" => "Position im Stereobild: links bis rechts.",
        "level" | "volume" => "Lautstärke.",
        "gain" => "Verstärkung in Dezibel.",
        "attack" => "Wie schnell der Effekt oder der Ton einsetzt.",
        "release" => "Wie lange der Effekt oder der Ton nachwirkt.",
        "decay" => "Wie schnell der Ton nach dem Anschlag abfällt.",
        "sustain" => "Pegel, auf dem der Ton gehalten wird.",
        "hold" => "Wie lange der Wert gehalten wird, bevor er abfällt.",
        "threshold" => "Ab diesem Pegel greift der Effekt ein.",
        "ratio" => "Wie stark Pegel über der Schwelle gedrückt werden.",
        "cutoff" => "Grenzfrequenz des Filters: wo der Klang abgeschnitten wird.",
        "resonance" => "Betonung an der Grenzfrequenz: hoch klingt spitz.",
        "feedback" | "fdbk" => "Wie viel vom Ausgang zurück in den Eingang läuft.",
        "time" => "Zeit zwischen den Wiederholungen oder Länge des Effekts.",
        "rate" | "speed" => "Geschwindigkeit der Bewegung.",
        "depth" => "Wie stark die Bewegung oder der Effekt wirkt.",
        "width" | "stereo" => "Stereobreite: wie weit der Klang auseinandergezogen wird.",
        "drive" => "Sättigung: wie stark der Klang angezerrt wird.",
        "shape" => "Form der Welle oder Kurve.",
        "smooth" => "Macht Übergänge weicher.",
        "tune" | "transpose" => "Stimmung in Halbtönen.",
        "sync" => "Läuft im Takt des Songs.",
        "phase" => "Startpunkt der Welle.",
        "diffusion" => "Wie verwaschen die Hallreflexionen sind.",
        "predelay" => "Pause, bevor der Hall einsetzt.",
        "room" | "size" => "Größe des Raums.",
        "color" => "Klangfarbe: dunkel bis hell.",
        "lo-cut" => "Schneidet tiefe Frequenzen vor dem Effekt ab.",
        "hi-cut" => "Schneidet hohe Frequenzen vor dem Effekt ab.",
        "length" => "Länge in Schritten oder Zeit.",
        "key" => "Von welchem Signal der Effekt gesteuert wird.",
        "ducking" => "Wie stark der Pegel abgesenkt wird, solange das Steuersignal läuft.",
        "velocity" => "Wie stark die Anschlagstärke wirkt.",
        "curve" => "Krümmung der Kurve.",
        "asymmetry" => "Macht die Verzerrung ungleich für oben und unten.",
        _ => return None,
    };
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_sentences_come_before_the_shared_ones_and_unknown_names_have_none() {
        assert!(
            param_help(ott::OTT, "Depth")
                .unwrap()
                .contains("UP und DOWN")
        );
        assert!(param_help(0, "Mix").is_some());
        assert_eq!(param_help(0, "Mix"), param_help(ott::OTT, "Mix"));
        assert_eq!(param_help(0, "no such param"), None);
    }
}
