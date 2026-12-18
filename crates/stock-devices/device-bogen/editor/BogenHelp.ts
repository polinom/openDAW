export namespace BogenHelp {
    const Texts: Readonly<Record<string, string>> = {
        mode: "Strings: each note takes the string a player would, notes on different strings sound together (double stops). Mono: one bow, notes slide legato. Poly: six free voices for sections and pads",
        strings: "How many strings the instrument has. Each string's open note is set to its right",
        material: "What the strings are made of: steel rings long and bright, gut is warm, silk soft, horsehair breathy and grainy",
        body: "The resonating body: wooden boxes of the violin family and viols, the snakeskin drums of the huqin, the skins of sarangi and rebab",
        size: "Body size: larger moves every body resonance lower, smaller moves it higher",
        resonance: "How much and how long the body resonates against the bare string",
        pressure: "Bow force, live while a note sounds. Too little and the string breaks into an airy higher tone, more is fuller and grittier",
        speed: "Bow speed, live while a note sounds: louder with the same character",
        position: "Where the bow meets the string: near the bridge is glassy and bright (sul ponticello), over the fingerboard soft (sul tasto)",
        rosin: "Bow noise: the rosin crackle as the hair slips and slightly uneven slips, louder in the attack and near the bridge. 0 is a clean bow. Horsehair strings grip it more",
        velocity: "How much key velocity changes the bow speed and the accent of each stroke",
        attack: "Time the bow takes to bite in",
        release: "Time the bow takes to lift off the string",
        articulation: "Arco bows the note, Tremolo bows it back and forth quickly, Spiccato bounces the bow once, Pizzicato plucks it",
        tremolo: "Bow strokes per second for Tremolo",
        brightness: "How bright the string sounds: the loss at the bridge",
        stiffness: "Stiffness of the string: its overtones run sharp, a metallic edge",
        finger: "How softly the string is stopped. Low is a finger on a hard fingerboard, high a finger pressing a string in the air (erhu) or touching it from the side (sarangi, kemenche): darker, softer",
        ring: "How long a string rings after the bow lifts. Open strings ring longer",
        sympathetic: "Sympathetic resonance: the open strings ring along with the notes they share overtones with",
        vibrato: "Finger vibrato depth, up to 80 cents",
        rate: "Vibrato rate",
        delay: "How long a note is held before the vibrato fades in",
        slide: "Portamento between legato notes on the same string",
        scoop: "Each note slides up into its pitch from below, up to three semitones (an erhu ornament)",
        mute: "A practice mute on the bridge (sordino): darker and quieter",
        detune: "Intonation: each note a little off and drifting slowly",
        width: "Stereo width of the strings and the body",
        volume: "Output volume",
        tuning: "Tuning system around the root, for maqam on kemenche and rebab or just intonation",
        root: "Root of the tuning system"
    }

    export const of = (path: string): string => Texts[path] ?? (path.startsWith("string") ? "Open note of this string" : "")
}
