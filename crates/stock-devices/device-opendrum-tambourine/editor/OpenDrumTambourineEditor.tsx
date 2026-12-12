import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {OpenDrumEditor} from "../../opendrum/opendrum/editor/OpenDrumEditor"

export default (context: PluginEditorContext): HTMLElement => OpenDrumEditor.create(context, {
    engine: "tambourine",
    sections: [
        {title: "JINGLES", color: "orange", columns: [["tune", "density", "ring", "bright"]]},
        {title: "SHAKE", color: "green", columns: [["swell", "shake", "head"]]},
        {title: "PLAY", color: "cream", columns: [["volume", "panning", "velocity", "play"]]}
    ]
})
