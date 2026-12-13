import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {OpenDrumEditor} from "../../opendrum/opendrum/editor/OpenDrumEditor"

export default (context: PluginEditorContext): HTMLElement => OpenDrumEditor.create(context, {
    engine: "tambourine",
    sections: [
        {title: "JINGLES", color: "orange", columns: [["kind", "tune", "ring", "bright"], ["spread", "click", "head"]]},
        {title: "SHAKE", color: "green", columns: [["gesture", "rate", "density", "strike"], ["swell", "shake"]]},
        {title: "PLAY", color: "cream", columns: [["volume", "panning", "velocity", "play"]]}
    ],
    menus: {kind: ["Brass", "Steel", "Muted", "Seeds", "Sleigh"], gesture: ["Hit", "Shake", "Roll", "Swirl"]}
})
