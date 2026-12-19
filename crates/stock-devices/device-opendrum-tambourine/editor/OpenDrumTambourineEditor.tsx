import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {OpenDrumEditor} from "../../opendrum/opendrum/editor/OpenDrumEditor"

const TYPES = ["Brass", "Steel", "Muted", "Seeds", "Sleigh", "Bronze", "Wood", "Beads", "Leaves", "Natural", "Crisp"]

export default (context: PluginEditorContext): HTMLElement => OpenDrumEditor.create(context, {
    engine: "tambourine",
    sections: [
        {title: "LAYERS", color: "purple",
            columns: [["kind", "kind2", "kind3"], ["level", "level2", "level3", "frame"]]},
        {title: "JINGLES", color: "orange",
            columns: [["tune", "ring", "bright", "metal"], ["spread", "click", "head", "headTune"]]},
        {title: "SHAKE", color: "green",
            columns: [["gesture", "rate", "density", "strike"], ["swell", "shake", "curve"]]},
        {title: "PLAY", color: "cream", columns: [["volume", "width", "velocity", "play"]]}
    ],
    menus: {kind: TYPES, kind2: TYPES, kind3: TYPES, gesture: ["Hit", "Shake", "Roll", "Swirl", "Triplet"]}
})
