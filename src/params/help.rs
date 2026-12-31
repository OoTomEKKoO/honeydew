//! One-sentence help for a control (owner's wish): shown under the value while a knob or slider is held. First by the
//! module and the param's name (the modules whose names mean something of their own), then by the name alone (the names
//! most modules share: Mix, Attack, Cutoff …). A control with no entry shows no help. The sentences are German, like
//! the owner's talk with the app; the names stay as the specs have them.

use honeydew_audio::distortion::DISTORTION;
use honeydew_audio::filter::FILTER;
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
        (sting::STING, "Density") => {
            "Wie viele Steps beim nächsten GENERATE Töne bekommen, der Rest sind Pausen."
        }
        (sting::STING, "Types") => {
            "Wie stark jeder Takt vom geschriebenen Pattern abweicht: Töne rutschen um ein bis drei Stufen der Tonleiter, Accents kippen. 0 = genau wie geschrieben, 100 = fast jeder Ton verändert. Jeder Takt ist anders, aber beim erneuten Abspielen derselbe."
        }
        (sting::STING, "Jumps") => {
            "Wie oft das Muster eine Oktave hoch springt (der typische 303-Bounce)."
        }
        (sting::STING, "Accents") => {
            "Wie viele Töne laut und hell akzentuiert werden: mehr Punch und Filter-Öffnung."
        }
        (sting::STING, "Slides") => "Wie viele Töne weich in den nächsten gleiten (Legato-Slide).",
        (sting::STING, "Fill") => {
            "Welcher Fill gespielt wird, solange du FILL gedrückt hältst (1 bis 16). Jede Nummer baut sich aus Teilen deines Patterns zusammen: gleiche Nummer, gleicher Fill. Jeder Druck würfelt eine neue Nummer; automatisierbar."
        }
        (sting::STING, "Shift Mode") => {
            "Ring: das Signal mal einer Sinusschwingung (metallisch). Shift: alle Töne um gleich viele Hz verschoben (unharmonisch). FM: der Ton biegt seine eigene Verzögerung, also moduliert er sich selbst. Square: wie Ring, aber mit Rechteck als Träger (härter, intensiver)."
        }
        (sting::STING, "Shift Amount") => {
            "Ring: Frequenz der Schwingung (20 Hz bis 4 kHz). Shift: Verschiebung in Hz, Mitte = keine. FM: Stärke der Verbiegung. Square: Frequenz des Rechtecks (20 Hz bis 4 kHz)."
        }
        (sting::STING, "Osc Bank") => {
            "Die Wellenform-Familie. ACID ist Puls bis Säge wie beim 303; die anderen 29 nutzen den WAVE-Regler jeweils anders: Sinus zur Säge, Wellenfalten, viele FM-Varianten (Index), Hard-Sync, Resonanz-Säge, Orgel, Ring, Stufen, Säge-Stapel, Quinten, Tanh-Sättigung, gleichgerichteter Sinus, Phase Distortion, Feedback-FM, Vokal-Formanten, Zupf-Ton, Zufalls-Wellen, Nadeln und Zufalls-Spektren."
        }
        (sting::STING, "Grit Accent") => {
            "Wie stark dieser Effekt vom Accent abhängt. 0: der Effekt läuft immer wie eingestellt. Höher: auf Schritten ohne Accent wird er leiser, auf Accents wird er voll nass und zusätzlich mehr aufgedreht (Drive). 100: nur auf Accents."
        }
        (sting::STING, "Resonator Accent") => {
            "Wie stark dieser Effekt vom Accent abhängt. 0: der Effekt läuft immer wie eingestellt. Höher: auf Schritten ohne Accent wird er leiser, auf Accents wird er voll nass und zusätzlich stärker rückgekoppelt und höher gestimmt. 100: nur auf Accents."
        }
        (sting::STING, "Shift Accent") => {
            "Wie stark dieser Effekt vom Accent abhängt. 0: der Effekt läuft immer wie eingestellt. Höher: auf Schritten ohne Accent wird er leiser, auf Accents wird er voll nass und zusätzlich weiter verschoben (höhere Frequenz). 100: nur auf Accents."
        }
        (sting::STING, "Space Accent") => {
            "Wie stark dieser Effekt vom Accent abhängt. 0: der Effekt läuft immer wie eingestellt. Höher: auf Schritten ohne Accent wird er leiser, auf Accents wird er voll nass und zusätzlich tiefer moduliert (mehr Tiefe). 100: nur auf Accents."
        }
        (sting::STING, "Chain") => {
            "AN: statt des einen Patterns spielt die Kette (bis zu 16 Felder aus A, B, C, D und FILL) ein Pattern nach dem anderen, jedes einmal. Mit EXPAND siehst du die Kette; das erste leere Feld beendet sie. FILL spielt das Pattern davor als Fill."
        }
        (sting::STING, "Swing") => "Hält jeden zweiten Step zurück: shuffle-Gefühl.",
        (sting::STING, "Sub") => {
            "Mischt eine Oktave tiefer ein Rechteck dazu: mehr Körper im Bass."
        }
        (sting::STING, "Detune") => {
            "Eine zweite Säge leicht verstimmt dazu: fetter, breiter Klang."
        }
        (sting::STING, "Filter") => {
            "LP 24 ist das klassische 303-Filter. LP 12 und LP 6 klingen offener und sanfter. Band lässt nur ein Frequenzband durch (nasal), High nimmt die Bässe weg, Notch schneidet eine Lücke hinein (phasig)."
        }
        (sting::STING, "Slide Time") => {
            "Wie schnell Slides gleiten: links schnell, rechts langsam."
        }
        (sting::STING, "Wobble") => {
            "Ein zum Tempo laufender Filter-LFO: der Klang wabert im Achtel-Takt."
        }
        (sting::STING, "Key Track") => "Wie stark sich der Filter mit der Tonhöhe mitbewegt.",
        (sting::STING, "Scale") => "Die Tonleiter, aus der das Muster seine Töne nimmt.",
        (sting::STING, "Root") => "Der Grundton des Musters.",
        (sting::STING, "Length") => {
            "Wie viele Steps das Muster lang ist (1 bis 16), kürzer ergibt Polyrhythmen."
        }
        (sting::STING, "Direction") => "In welche Richtung das Muster läuft.",
        (sting::STING, "Rate") => {
            "Wie schnell die Steps laufen: 1/16 ist normal, 1/8 halb so schnell."
        }
        (sting::STING, "Loop") => {
            "Reset: das Muster beginnt in jedem Takt neu. Free: es läuft frei weiter."
        }
        (sting::STING, "Seed") => {
            "Die Nummer des Würfelwurfs: dieselbe Nummer mit denselben Reglern ergibt immer dasselbe Muster. Drehen würfelt ein neues Muster."
        }
        (sting::STING, "Live") => {
            "An: Density, Jumps, Accent, Slide und Length schreiben das Muster beim Drehen aus dem Seed neu. Aus: das Muster bleibt."
        }
        (sting::STING, "Transpose") => "Schiebt das ganze Muster um Halbtöne nach oben oder unten.",
        (sting::STING, "Octave") => "Schiebt das ganze Muster um ganze Oktaven.",
        (sting::STING, "Ratchet") => {
            "Wie oft ein Step zweimal kurz hintereinander anschlägt (Roll-Effekt)."
        }
        (sting::STING, "Noise") => "Mischt Rauschen vor den Filter: rauchig, Hi-Hat-artig.",
        (sting::STING, "Unison") => {
            "Zwei weitere leicht verstimmte Sägen dazu: breiter, Trance-Lead-Klang."
        }
        (sting::STING, "Env Attack") => {
            "Wie langsam sich der Filter pro Ton öffnet: 0 ist der harte 303-Zap, mehr ergibt ein weiches Wow."
        }
        (sting::STING, "Env Curve") => {
            "Biegt den Filter-Verlauf: höher fällt er steiler ab (kürzer, knackiger)."
        }
        (sting::STING, "Gate") => {
            "Wie lang jeder Ton im Step klingt (2 bis 98 Prozent, Mitte = 50). Gebundene Töne (TIE) und Slides ignorieren das."
        }
        (sting::STING, "LFO Shape") => {
            "Die Form des LFO: Sinus, Dreieck, Säge, Rechteck, Zufallsstufen im Takt (S&H, nur synchron) oder NOTE: bei jedem neu angeschlagenen Ton ein neuer Zufallswert (Slides und gebundene Töne behalten ihn)."
        }
        (sting::STING, "LFO Sync") => {
            "FREE läuft mit der Rate frei in Hz. Die Brüche (1/16 bis 4 Takte) laufen im Tempo des Songs."
        }
        (sting::STING, "LFO Depth") => {
            "Wie stark der LFO den gewählten Regler bewegt. Minus dreht ihn um. Mit MAP wählst du den Regler."
        }
        (sting::STING, "LFO Target") => "Der Regler, dessen Tiefe der DEPTH-Knopf gerade zeigt.",
        (sting::STING, "FX") => "Schaltet alle drei Effekte dieser Seite auf einmal aus (Bypass).",
        (sting::STING, "Dist Mode") => {
            "Die Verzerrung: Tube (weich), 303 (Diode des Originals), Clip (hart), Fold (faltet die Welle), Crush (Bits und Samplerate)."
        }
        (sting::STING, "Dist Mix") => "Wie viel verzerrtes Signal zum trockenen kommt.",
        (sting::STING, "Res Mode") => {
            "Der Resonator: Phaser (4 oder 8 Stufen), Comb plus (metallisch), Comb minus (hohl) oder Formant (Vokale)."
        }
        (sting::STING, "Res Freq") => {
            "Die Frequenz des Resonators. Beim Formant wählt sie den Vokal (A, E, I, O, U)."
        }
        (sting::STING, "Res FB") => {
            "Die Resonanz (Rückkopplung) des Resonators: mehr ist schärfer."
        }
        (sting::STING, "Res Mix") => "Wie viel Resonator zum trockenen Signal kommt.",
        (sting::STING, "Mod Mode") => {
            "Raum und Bewegung: Chorus (breit, weich), Flanger (jagender Kammfilter) oder Widener (macht ein Mono-Signal breit)."
        }
        (sting::STING, "Mod Rate") => "Wie schnell Chorus und Flanger schwingen.",
        (sting::STING, "Mod Depth") => "Wie tief die Bewegung ist, beim Widener wie breit.",
        (sting::STING, "Mod Mix") => "Wie viel Effekt zum trockenen Signal kommt.",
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
