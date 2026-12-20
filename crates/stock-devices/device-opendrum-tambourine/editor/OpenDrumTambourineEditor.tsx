import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {OpenDrumEditor} from "../../opendrum/opendrum/editor/OpenDrumEditor"

const Types = ["Brass", "Steel", "Muted", "Seeds", "Sleigh", "Bronze", "Wood", "Beads", "Leaves", "Natural", "Crisp"]
const Gestures = ["Hit", "Shake", "Roll", "Swirl", "Triplet"]

export default (context: PluginEditorContext): HTMLElement => OpenDrumEditor.create(context, {
    engine: "tambourine",
    pages: {label: "Layer", colors: ["orange", "green", "blue"], named: "kind",
        solo: {level: "level", mute: ["head", "frame"]},
        toggles: [{name: "mute", label: "M"}, {name: "solo", label: "S"}]},
    sections: [
        {title: "LAYERS", color: "yellow", picks: true,
            columns: [["kind", "kind2", "kind3"], ["level", "level2", "level3"]]},
        {title: "LAYER", color: "orange", paged: true,
            columns: [["tune", "ring", "bright"], ["metal", "spread", "click"],
                ["gesture", "rate", "density", "strike"], ["swell", "shake", "curve"]]},
        {title: "BODY", color: "purple", columns: [["head", "headTune", "frame"]]},
        {title: "PLAY", color: "cream", columns: [["volume", "width", "velocity", "play"]]}
    ],
    menus: {kind: Types, kind2: Types, kind3: Types, gesture: Gestures, gesture2: Gestures, gesture3: Gestures}
})
