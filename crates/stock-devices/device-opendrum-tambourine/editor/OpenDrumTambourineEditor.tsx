import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {OpenDrumEditor} from "../../opendrum/opendrum/editor/OpenDrumEditor"

const Types = ["Brass", "Steel", "Muted", "Seeds", "Sleigh", "Bronze", "Wood", "Beads", "Leaves", "Natural", "Crisp"]

export default (context: PluginEditorContext): HTMLElement => OpenDrumEditor.create(context, {
    engine: "tambourine",
    sections: [
        {title: "LAYER", color: "orange", tabs: 3,
            columns: [["kind", "level", "tune", "ring"], ["bright", "metal", "spread", "click"]]},
        {title: "BODY", color: "purple", columns: [["head", "headTune", "frame"]]},
        {title: "SHAKE", color: "green",
            columns: [["gesture", "rate", "density", "strike"], ["swell", "shake", "curve"]]},
        {title: "PLAY", color: "cream", columns: [["volume", "width", "velocity", "play"]]}
    ],
    menus: {kind: Types, kind2: Types, kind3: Types, gesture: ["Hit", "Shake", "Roll", "Swirl", "Triplet"]}
})
