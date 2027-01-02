//! One-sentence help for a control (owner's wish): shown under the value while a knob or slider is held. First by the
//! module and the param's name (the modules whose names mean something of their own), then by the name alone (the names
//! most modules share: Mix, Attack, Cutoff …). A control with no entry shows no help. The sentences are German, like
//! the owner's talk with the app; the names stay as the specs have them.

use honeydew_audio::analyzer::ANALYZER;
use honeydew_audio::distortion::DISTORTION;
use honeydew_audio::eq_one::EQ_ONE;
use honeydew_audio::filter::FILTER;
use honeydew_audio::limiter_one::LIMITER;
use honeydew_audio::room_one::ROOM_ONE;
use honeydew_audio::sampler::SAMPLER;
use honeydew_audio::{dual_filter, fm_mod, mseg, ott, sting, trance_gate};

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
        (ott::OTT, "Fat") => "Sättigt jedes Band für sich: mehr Obertöne, dichter und wärmer.",
        (ott::OTT, "Low") => "Lautstärke des Bassbands (unter 100 Hz) nach der Kompression.",
        (ott::OTT, "Mid") => {
            "Lautstärke des Mittenbands (100 Hz bis 2,5 kHz) nach der Kompression."
        }
        (ott::OTT, "High") => "Lautstärke des Höhenbands (über 2,5 kHz) nach der Kompression.",
        (mseg::RANDOM, "Rate") => "Wie schnell neue Zufallswerte gewählt werden.",
        (mseg::RANDOM, "Chaos") => "Wie stark die Werte springen: wenig bleibt nah am Vorigen.",
        (mseg::RANDOM, "Steps") => {
            "Wie viele Werte sich wiederholen, bevor das Muster von vorn beginnt."
        }
        (mseg::RANDOM, "Shape") => "Form zwischen den Werten: eckig oder weich.",
        (DISTORTION, "Drive A" | "Drive B") => {
            "Wie stark diese Art verzerrt. Die Lautstärke bleibt dabei etwa gleich."
        }
        (DISTORTION, "Shape") => "Der Charakter der gewählten Art, von weich bis hart.",
        (DISTORTION, "Skew") => "Verzerrt die obere und die untere Hälfte der Welle verschieden.",
        (DISTORTION, "A - B") => {
            "Wie viel von A und wie viel von B zu hören ist. Bei LOW A HIGH B, wo B übernimmt."
        }
        (DISTORTION, "Mix") => "Wie viel verzerrter Klang zum sauberen kommt.",
        (DISTORTION, "Low" | "High") => "Nur zwischen diesen beiden Tonhöhen wird verzerrt.",
        (EQ_ONE, "Out") => "Lautstärke nach allen Bändern.",
        (EQ_ONE, "Same Level") => {
            "Gleicht aus, was die Bänder lauter oder leiser machen. So hörst du nur den Klang."
        }
        (EQ_ONE, n) if n.ends_with("Freq") => "Die Tonhöhe, an der dieses Band arbeitet.",
        (EQ_ONE, n) if n.ends_with("Gain") => "Hebt diesen Bereich an oder senkt ihn ab.",
        (EQ_ONE, n) if n.ends_with("Width") => {
            "Wie breit das Band greift. Bei Band 1 und 6: die Betonung am Rand."
        }
        (EQ_ONE, n) if n.ends_with("Dynamic") => {
            "Das Band arbeitet nur so viel, wie der Bereich gerade laut ist. Ganz links immer gleich."
        }
        (EQ_ONE, n) if n.ends_with("Mid - Side") => {
            "Links wirkt das Band nur auf die Mitte, rechts nur auf die Seiten."
        }
        (ANALYZER, "Shift") => "Spielt diese Spur etwas später, damit sie zur anderen passt.",
        (ANALYZER, "Up To") => "Bis zu welcher Tonhöhe PHASE hinhört.",
        (ANALYZER, "Mono To") => "Legt alles unter dieser Tonhöhe in die Mitte.",
        (ANALYZER, "Speed") => "Wie schnell das Bild dem Klang folgt.",
        (ANALYZER, "Tilt") => "Kippt das Bild, damit Höhen und Tiefen gleich hoch stehen.",
        (ANALYZER, "Zoom") => "Zeigt ein kleineres Stück der Welle. Im Bild ziehen verschiebt es.",
        (ANALYZER, "Height") => "Zeichnet die Welle höher. Am Klang ändert sich nichts.",
        (ANALYZER, "Target") => "Wie laut es werden soll: das grüne Band im Bild.",
        (ANALYZER, "Time") => "Wie weit das Bild zurückreicht.",
        (LIMITER, "Loud") => "Wie laut es wird. Mit AUTO findet er es selbst.",
        (LIMITER, "Body") => "Holt leise Stellen hoch: voller und dichter.",
        (LIMITER, "Bite") => "Links sauber und weich, rechts hart und mit Biss.",
        (LIMITER, "Ceiling") => "Lauter als hier wird es nie.",
        (ROOM_ONE, "Time") => "Abstand der Echos, immer im Takt des Songs.",
        (ROOM_ONE, "Repeats") => {
            "Wie oft das Echo wiederkommt. Das erste Echo bleibt dabei immer gleich laut."
        }
        (ROOM_ONE, "L - R") => {
            "Rechts kommt später oder früher als links: ein wenig macht breit, viel gibt einen eigenen Rhythmus."
        }
        (ROOM_ONE, "Echo Tone") => "Nach links wird jede Wiederholung dunkler, nach rechts dünner.",
        (ROOM_ONE, "Echo Width") => "Wie weit die Echos links und rechts auseinander liegen.",
        (ROOM_ONE, "Echo") => "Lautstärke der Echos, ganz links aus.",
        (ROOM_ONE, "Length") => {
            "Wie lange der Raum nachklingt. Jede Art hat ihren eigenen Bereich."
        }
        (ROOM_ONE, "Distance") => "Links steht der Klang nah vor dir, rechts weit hinten im Raum.",
        (ROOM_ONE, "Bright") => "Wie hell der Raum klingt.",
        (ROOM_ONE, "Motion") => "Der Raum schwebt leicht, das macht ihn lebendig.",
        (ROOM_ONE, "Clear") => {
            "Räumt auf: weniger Matsch unten, und der Raum weicht dem Klang aus, solange er spielt."
        }
        (ROOM_ONE, "Room") => "Lautstärke des Raums, ganz links aus.",
        (ROOM_ONE, "Duck") => "Echo und Raum gehen zurück, solange der Klang selbst spielt.",
        (ROOM_ONE, "Return") => "Wie schnell Echo und Raum danach wiederkommen.",
        (ROOM_ONE, "Low Cut" | "High Cut") => "Schneidet Tiefen oder Höhen von Echo und Raum ab.",
        (ROOM_ONE, "Mix") => "In der Mitte sind Klang und Effekt beide ganz da.",
        (FILTER, "Shape") => {
            "Der eigene Regler des gewählten Typs, zum Beispiel wie weit der Tiefpass zum Hochpass wird oder welcher Vokal klingt."
        }
        (FILTER, "Drive") => "Sättigung mitten im Filter: mehr Biss, ohne lauter zu werden.",
        (FILTER, "Stereo") => "Links und rechts filtern verschieden: der Klang wird breit.",
        (FILTER, "Env Amount") => {
            "Wie weit jeder Ton das Filter öffnet, nach links schließt er es."
        }
        (FILTER, "Key Track") => "Hohe Töne öffnen das Filter weiter als tiefe.",
        (SAMPLER, "Grain Scan" | "Cycle Scan" | "Spectral Scan") => {
            "Wie schnell der Klang durchlaufen wird: Mitte steht, links rückwärts, rechts vorwärts."
        }
        (SAMPLER, "Spectral Position") => "Die Stelle im Klang, an der der Ton beginnt.",
        (SAMPLER, "Grain Edge") => "Wie hart jedes Korn beginnt und endet.",
        (SAMPLER, "Grain Timing") => "Körner gleichmäßig wie ein Uhrwerk oder zufällig verteilt.",
        (SAMPLER, "Grain Color") => {
            "Jedes Korn bekommt sein eigenes Filter: keins klingt wie das andere."
        }
        (SAMPLER, "Grain Density") => {
            "FREE: DENSITY zählt die Körner. NO GAPS: sie überlappen immer. KEY: die Taste bestimmt, wie viele es sind, sie werden selbst zum Ton."
        }
        (SAMPLER, "Grain Overlap") => {
            "Wie viele Körner übereinander liegen: 1 lässt sie hart aufeinander folgen, viele werden dicht und weich."
        }
        (SAMPLER, "Grain Glide") => {
            "Jedes Korn rutscht in der Tonhöhe, nach links hinunter, nach rechts hinauf."
        }
        (SAMPLER, "Grain Even") => "Macht leise Körner so laut wie die lauten.",
        (SAMPLER, "Swarm") => "Vier Wolken statt einer, die auseinander ziehen: breit und dicht.",
        (SAMPLER, "Grain Feedback") => "Schickt die Körner im Kreis zurück in sich selbst.",
        (SAMPLER, "Grain Formant") => "Färbt dunkler oder heller, der Ton bleibt stehen.",
        (SAMPLER, "Grain Hits") => "Körner beginnen nur auf den Anschlägen im Klang.",
        (SAMPLER, "Life") => "Hält den stehenden Klang lebendig, 0 friert ihn ganz ein.",
        (SAMPLER, "Space Release") => "Wie lange die Töne nachklingen.",
        (SAMPLER, "Space Delay") => "Hohe und tiefe Teile kommen verschieden spät.",
        (SAMPLER, "Space Low / High") => {
            "Ob eher die Tiefen oder eher die Höhen in den Raum gehen."
        }
        (SAMPLER, "Space Feedback") => "Wie viel davon wiederkehrt.",
        (SAMPLER, "Spread") => "Wie weit um POSITION herum die Körner geholt werden.",
        (SAMPLER, "Form Punch") => "Hebt jeden Anschlag im Sample hervor.",
        (SAMPLER, "Robot") => "Alle Stimmen sprechen auf einem Ton, wie ein Roboter.",
        (SAMPLER, "Thin") => "Lässt nur die stärksten Obertöne übrig.",
        (SAMPLER, "Scramble") => "Wirft die Obertöne durcheinander.",
        (SAMPLER, "Flip") => "Dreht das Spektrum um: tief wird hoch.",
        (fm_mod::FM_MOD, "Anti-Alias") => "Mehr Oversampling gegen Zischen, braucht mehr CPU.",
        (trance_gate::TRANCE_GATE, "Steps") => "Länge des Musters, bis 32 Steps.",
        (trance_gate::TRANCE_GATE, "Attack") => "Wie schnell das Gate sich öffnet.",
        (trance_gate::TRANCE_GATE, "Release") => "Wie schnell das Gate sich schließt.",
        (trance_gate::TRANCE_GATE, "Depth") => "Wie tief die Lücken sind: 100 % ist ganz still.",
        (trance_gate::TRANCE_GATE, "Density") => "Wie viele Steps ein Zufallsmuster einschaltet.",
        (trance_gate::TRANCE_GATE, "Swing") => "Hält jeden zweiten Step zurück: shuffle-Gefühl.",
        (sting::STING, "Shape") => "Formt die Welle um, von einem Ende zum anderen.",
        (sting::STING, "Sub") => "Ein tiefer Ton eine Oktave darunter, am Filter vorbei.",
        (sting::STING, "Thick") => "Legt verstimmte Kopien dazu: breiter und dicker.",
        (sting::STING, "Glide") => "Wie lange ein SLIDE zum nächsten Ton braucht.",
        (sting::STING, "Env") => "Wie weit jeder Ton den Filter aufreißt.",
        (sting::STING, "Attack") => "Wie weich der Filter aufgeht. 0 ist sofort da.",
        (sting::STING, "Decay") => "Wie schnell der Filter wieder zugeht.",
        (sting::STING, "Accent") => "Wie viel lauter und heller die betonten Töne werden.",
        (sting::STING, "Drive") => "Wie stark verzerrt wird.",
        (sting::STING, "Gate") => "Wie lange jeder Ton gehalten wird, als Anteil seines Steps.",
        (sting::STING, "Wild") => {
            "Wie weit sich DICE von dem entfernt, was die ENGINE sonst macht."
        }
        (sting::STING, "Density") => "Wie viele Steps DICE mit Tönen füllt, der Rest sind Pausen.",
        (sting::STING, "Range") => "Wie weit die Töne von DICE auseinander liegen.",
        (sting::STING, "Accents") => "Wie viele Töne DICE betont.",
        (sting::STING, "Slides") => "Wie viele Töne DICE in den nächsten gleiten lässt.",
        (sting::STING, "Vary") => {
            "Beim Abspielen klingt jeder Takt ein wenig anders. 0 ist genau wie geschrieben."
        }
        (sting::STING, "Morph") => "Wandert vom gewählten GROOVE durch alle anderen.",
        (sting::STING, "Depth") => "Wie stark der GROOVE wirkt. 0 ist ganz gerade.",
        (sting::STING, "Steps") => "Wie viele Steps das Pattern hat.",
        (sting::STING, "Repeat") => "So viele Steps werden vor jeder Takthälfte wiederholt.",
        (sting::STING, "Turn Rhythm") => {
            "Dreht den Rhythmus um so viele Steps, die Melodie bleibt."
        }
        (sting::STING, "Turn Note") => "Dreht die Melodie um so viele Töne, der Rhythmus bleibt.",
        (sting::STING, "Turn Accent") => "Dreht die Betonungen um so viele Steps.",
        (sting::STING, "Mirror") => "Stellt die Melodie auf den Kopf: hoch wird tief.",
        (sting::STING, "Spread") => "Wirft Töne in höhere Oktaven.",
        (sting::STING, "Thin") => "Lässt schwache Töne weg, die betonten bleiben am längsten.",
        (sting::STING, "Bite") => "Macht den Anschlag des Filters kürzer und schärfer.",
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
