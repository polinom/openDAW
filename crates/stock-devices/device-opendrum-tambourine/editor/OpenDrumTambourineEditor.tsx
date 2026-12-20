import type {Func} from "@opendaw/lib-std"
import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {OpenDrumEditor} from "../../opendrum/opendrum/editor/OpenDrumEditor"

const Types = ["Brass", "Steel", "Muted", "Seeds", "Sleigh", "Bronze", "Wood", "Beads", "Leaves", "Natural", "Crisp"]
const Gestures = ["Hit", "Shake", "Roll", "Swirl", "Triplet"]
// each Type's lowest partial at Tune 1 (the rustle's low edge for Leaves) and the head's, in Hz, as tambourine.rs has them
const TypeHertz = [2350, 3150, 2350, 2700, 1850, 1650, 900, 1900, 800, 4040, 5600]
const HeadHertz = 185
const typeHertz = (kind: string): Func<OpenDrumEditor.Value, number> => value =>
    TypeHertz[Math.round(value(kind))] ?? TypeHertz[0]

export default (context: PluginEditorContext): HTMLElement => OpenDrumEditor.create(context, {
    engine: "tambourine",
    pages: {label: "Layer", colors: ["orange", "green", "blue"], named: "kind",
        solo: {level: "level", mute: ["head", "frame"]},
        toggles: [{name: "mute", label: "Mute", icon: "Mute", activeColor: "orange"},
            {name: "solo", label: "Solo", icon: "Solo", activeColor: "yellow"}]},
    sections: [
        {title: "LAYERS", color: "gray", picks: true,
            columns: [["kind", "kind2", "kind3"], ["level", "level2", "level3"], ["pan", "pan2", "pan3"]]},
        {title: "LAYER", color: "orange", paged: true,
            columns: [["tune", "ring", "bright"], ["metal", "spread", "click"],
                ["gesture", "rate", "density", "strike"], ["swell", "shake", "curve"]]},
        {title: "BODY", color: "purple", columns: [["head", "headTune", "frame"]]},
        {title: "PLAY", color: "cream", columns: [["volume", "width", "velocity", "play"]]}
    ],
    menus: {kind: Types, kind2: Types, kind3: Types, gesture: Gestures, gesture2: Gestures, gesture3: Gestures},
    pitches: {tune: typeHertz("kind"), tune2: typeHertz("kind2"), tune3: typeHertz("kind3"), headTune: () => HeadHertz}
})
