import type {Func} from "@opendaw/lib-std"
import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {OpenDrumEditor} from "./opendrum/OpenDrumEditor"

const Types = ["Maple", "Brass", "Steel", "Piccolo", "Field", "Deep", "Cajon", "Frame", "Wood Block", "Plank",
    "Steel Pipe", "Trash Can", "Sheet Metal", "Bucket", "808", "909", "Noise"]
const Pres = ["Off", "Reverse", "Riser", "Suck", "Flam", "Ruff"]
const Noises = ["White", "Pink", "Brown", "Crackle", "Metal", "Digital"]
const Syncs = ["Free", "1/64", "1/32", "1/16", "1/8", "1/4", "1/2", "1 Bar"]
// each Type's lowest mode at Tune 1 in Hz, as layered_snare.rs has them
const TypeHertz = [185, 200, 215, 330, 140, 125, 95, 110, 780, 240, 410, 290, 160, 160, 238, 180, 1000]
const typeHertz = (kind: string): Func<OpenDrumEditor.Value, number> => value =>
    TypeHertz[Math.round(value(kind))] ?? TypeHertz[0]

export default (context: PluginEditorContext): HTMLElement => OpenDrumEditor.create(context, {
    engine: "layered_snare",
    pages: {label: "Layer", colors: ["orange", "green", "blue"], named: "kind",
        solo: {level: "level", mute: ["room"]},
        silence: {mute: "mute", solo: "solo"},
        toggles: [{name: "mute", label: "Mute", icon: "Mute", activeColor: "orange"},
            {name: "solo", label: "Solo", icon: "Solo", activeColor: "yellow"},
            {name: "invert", label: "Invert polarity", text: "Ø", activeColor: "blue"}]},
    sections: [
        {title: "LAYERS", color: "gray", picks: true,
            columns: [["kind", "kind2", "kind3"], ["level", "level2", "level3"], ["pan", "pan2", "pan3"]]},
        {title: "LAYER", color: "orange", paged: true,
            columns: [["tune", "decay", "tone", "bend"], ["strike", "position", "ring", "damp"],
                ["wires", "wireDecay", "wireTone", "tension"], ["noise", "noiseType", "noisePitch", "noiseWidth"],
                ["noiseDecay", "snap", "rim", "delay"]]},
        {title: "PRE", color: "orange", paged: true, columns: [["pre", "sync", "length"], ["amount", "preTone", "curve"]]},
        {title: "SMACK", color: "red", columns: [["punch", "drive", "clip", "room"]]},
        {title: "PLAY", color: "cream", columns: [["volume", "width", "velocity", "play"], ["align"]]}
    ],
    menus: {kind: Types, kind2: Types, kind3: Types, pre: Pres, pre2: Pres, pre3: Pres, sync: Syncs, sync2: Syncs, sync3: Syncs,
        noiseType: Noises, noiseType2: Noises, noiseType3: Noises},
    pitches: {tune: typeHertz("kind"), tune2: typeHertz("kind2"), tune3: typeHertz("kind3")},
    switches: {align: "Align"},
    linked: "linked"
})
