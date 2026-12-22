#!/usr/bin/env python3
"""Writes schema.json and vendor/opendrum-device/src/layered_snare.rs from one table of Layered Snare's parameters."""
import json, os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BOX = "polinom.layeredsnare:LayeredSnareDeviceBox"
TYPES = ["Maple", "Brass", "Steel", "Piccolo", "Field", "Deep", "Cajon", "Frame", "Wood Block", "Plank",
         "Steel Pipe", "Trash Can", "Sheet Metal", "Bucket", "808", "909", "Noise"]
PRES = ["Off", "Reverse", "Riser", "Suck", "Flam", "Ruff"]
SYNCS = ["Free", "1/64", "1/32", "1/16", "1/8", "1/4", "1/2", "1 Bar"]
MODES = ["Mono", "Poly", "Gate"]

# key, field, label, kind, range or labels, default, unit, digits, rust target
GLOBAL = [
    (10, "volume", "Volume", "lin", (-36, 6), 0.0, "dB", None, "params.volume"),
    (11, "velocity", "Velocity", "uni", None, 0.5, "%", None, "params.velocity"),
    (12, "play", "Mode", "menu", MODES, 0, "", None, "params.play = play(value)"),
    (13, "width", "Width", "uni", None, 0.5, "%", None, "params.width"),
    (20, "punch", "Punch", "bi", None, 0.3, "%", None, "params.punch"),
    (21, "drive", "Drive", "lin", (0, 24), 0.0, "dB", None, "params.drive"),
    (22, "clip", "Clip", "uni", None, 0.2, "%", None, "params.clip"),
    (23, "room", "Room", "uni", None, 0.15, "%", None, "params.room"),
    (24, "align", "Phase Align", "bool", None, False, "", None, "params.align = value >= 0.5"),
]
# offset, field, label, kind, range, defaults of the three layers, unit, digits, Layer field
LAYER = [
    (0, "kind", "Type", "menu", TYPES, (0, 15, 16), "", None, "kind = Kind::of(value)"),
    (1, "level", "Level", "uni", None, (1.0, 0.5, 0.35), "%", None, "level"),
    (2, "pan", "Pan", "bi", None, (0.0, 0.0, 0.0), "%", None, "pan"),
    (3, "mute", "Mute", "bool", None, (False, False, False), "", None, "mute = value >= 0.5"),
    (4, "solo", "Solo", "bool", None, (False, False, False), "", None, "solo = value >= 0.5"),
    (5, "tune", "Tune", "exp", (0.25, 4.0), (1.0, 1.0, 1.0), "", 2, "tune"),
    (6, "decay", "Decay", "exp", (0.02, 3.0), (0.3, 0.18, 0.12), "s", 1, "decay"),
    (7, "tone", "Tone", "uni", None, (0.5, 0.5, 0.7), "%", None, "tone"),
    (8, "bend", "Bend", "lin", (0, 24), (2.0, 7.0, 2.0), "st", 1, "bend"),
    (9, "strike", "Strike", "uni", None, (0.6, 0.6, 0.6), "%", None, "strike"),
    (10, "position", "Position", "uni", None, (0.4, 0.2, 0.4), "%", None, "position"),
    (11, "ring", "Ring", "uni", None, (0.5, 0.5, 0.5), "%", None, "ring"),
    (12, "damp", "Damp", "uni", None, (0.3, 0.3, 0.3), "%", None, "damp"),
    (13, "wires", "Wires", "uni", None, (0.7, 0.0, 0.0), "%", None, "wires"),
    (14, "wireDecay", "Wire Decay", "exp", (0.02, 2.0), (0.25, 0.25, 0.25), "s", 1, "wire_decay"),
    (15, "wireTone", "Wire Tone", "uni", None, (0.45, 0.45, 0.45), "%", None, "wire_tone"),
    (16, "tension", "Tension", "uni", None, (0.6, 0.6, 0.6), "%", None, "tension"),
    (17, "snap", "Snap", "uni", None, (0.4, 0.2, 0.0), "%", None, "snap"),
    (18, "rim", "Rim", "uni", None, (0.0, 0.0, 0.0), "%", None, "rim"),
    (19, "delay", "Delay", "lin", (0, 0.05), (0.0, 0.0, 0.0), "s", 1, "delay"),
]
NOISES = ["White", "Pink", "Brown", "Crackle", "Metal", "Digital"]
# added in 1.1.0, each layer's noise at 90, 95 and 100
NOISE = [
    (0, "noise", "Noise", "uni", None, (0.0, 0.0, 0.0), "%", None, "noise"),
    (1, "noiseType", "Noise Type", "menu", NOISES, (0, 0, 0), "", None, "noise_type = Noise::of(value)"),
    (2, "noisePitch", "Noise Pitch", "exp", (100.0, 16000.0), (3000.0, 3000.0, 4500.0), "Hz", 0, "noise_pitch"),
    (3, "noiseWidth", "Noise Width", "uni", None, (0.6, 0.6, 0.6), "%", None, "noise_width"),
    (4, "noiseDecay", "Noise Decay", "exp", (0.02, 2.0), (0.15, 0.15, 0.12), "s", 1, "noise_decay"),
]
# 1.2.0: the pre-attack per layer, the first layer's at the former global keys 14 to 19
PRE = [
    (0, "pre", "Pre Type", "menu", PRES, (0, 0, 0), "", None, "pre = Pre::of(value)"),
    (1, "sync", "Pre Sync", "menu", SYNCS, (0, 0, 0), "", None, "sync"),
    (2, "length", "Pre Length", "exp", (2.0, 2000.0), (250.0, 250.0, 250.0), "ms", 1, "length"),
    (3, "amount", "Pre Amount", "uni", None, (0.7, 0.7, 0.7), "%", None, "amount"),
    (4, "preTone", "Pre Tone", "uni", None, (0.6, 0.6, 0.6), "%", None, "pre_tone"),
    (5, "curve", "Pre Curve", "bi", None, (0.0, 0.0, 0.0), "%", None, "curve"),
]
# 1.2.0: each layer's polarity
INVERT = [(0, "invert", "Invert", "bool", None, (False, False, False), "", None, "invert = value >= 0.5")]
LAYER_KEYS = [30, 50, 70]
NOISE_KEYS = [90, 95, 100]
PRE_KEYS = [14, 105, 111]
INVERT_KEYS = [117, 118, 119]

RULES = {"accepts": ["Modulation", "Automation", "MIDIControl", "MacroMapping"], "mandatory": False}


def field(name, label, kind, span, value, unit, digits):
    if kind == "bool":
        return {"type": "boolean", "name": name, "pointerRules": RULES, "value": value,
                "parameter": {"name": label, "description": f"{label} (off or on)"}}
    if kind == "menu":
        return {"type": "int32", "name": name, "value": value, "pointerRules": RULES,
                "constraints": {"length": len(span)}, "unit": "",
                "parameter": {"name": label, "labels": span,
                              "description": f"{label} (0-{len(span) - 1}): {', '.join(span)}"}}
    entry = {"type": "float32", "name": name, "value": value, "pointerRules": RULES}
    parameter = {"name": label}
    if kind == "uni":
        entry["constraints"] = "unipolar"
        parameter["description"] = f"{label} (0.0 to 1.0)"
    elif kind == "bi":
        entry["constraints"] = "bipolar"
        parameter["description"] = f"{label} (-1.0 to 1.0)"
    else:
        low, high = span
        entry["constraints"] = {"min": low, "max": high, "scaling": "linear" if kind == "lin" else "exponential"}
        words = {"ms": " in ms", "s": " in seconds", "dB": " in dB", "st": " in semitones", "Hz": " in Hz"}.get(unit, "")
        parameter["description"] = f"{label}{words} ({low} to {high})"
        if unit in ("s", "Hz"):
            parameter["unitPrefix"] = True
    if digits is not None:
        parameter["fractionDigits"] = digits
    entry["unit"] = unit
    entry["parameter"] = parameter
    return entry


def mapping(kind, span):
    if kind == "bool":
        return "Mapping::Toggle"
    if kind == "menu":
        return f"Mapping::Index({len(span)})"
    if kind == "uni":
        return "Mapping::Linear(0.0, 1.0)"
    if kind == "bi":
        return "Mapping::Linear(-1.0, 1.0)"
    low, high = (float(value) for value in span)
    return f"Mapping::{'Linear' if kind == 'lin' else 'Exponential'}({low!r}, {high!r})"


def rows():
    entries = [(key, name, label, kind, span, value, unit, digits, ("global", target))
               for key, name, label, kind, span, value, unit, digits, target in GLOBAL]
    tables = [(LAYER_KEYS, LAYER), (NOISE_KEYS, NOISE), (PRE_KEYS, PRE), (INVERT_KEYS, INVERT)]
    for slot, base, table in [(slot, keys[slot], table) for keys, table in tables for slot in range(3)]:
        for offset, name, label, kind, span, values, unit, digits, target in table:
            suffix = "" if slot == 0 else str(slot + 1)
            entries.append((base + offset, name + suffix, f"{label} {slot + 1}", kind, span, values[slot], unit,
                            digits, ("layer", slot, target)))
    return sorted(entries)


def schema():
    fields = {
        "1": {"type": "pointer", "name": "host", "pointerType": "InstrumentHost", "mandatory": True},
        "2": {"type": "string", "name": "label"},
        "3": {"type": "string", "name": "icon"},
        "4": {"type": "boolean", "name": "enabled", "value": True},
        "5": {"type": "boolean", "name": "minimized", "value": False},
        # 1.2.0: the editor's controls that adjust every layer together, their names comma separated
        "200": {"type": "string", "name": "linked"},
    }
    for key, name, label, kind, span, value, unit, digits, _target in rows():
        fields[str(key)] = field(name, label, kind, span, value, unit, digits)
    return [{"type": "box", "class": {"name": BOX, "fields": fields},
             "pointerRules": {"accepts": ["Device", "Selection", "MetaData", "SideChain"], "mandatory": False},
             "tags": {"type": "device", "device-type": "instrument", "content": "notes"}}]


def rust():
    entries = rows()
    params = "\n".join(f"        Param {{key: {key}, mapping: {mapping(kind, span)}}},"
                       for key, _name, _label, kind, span, *_rest in entries).rstrip(",")
    arms = []
    for index, (_key, *_middle, target) in enumerate(entries):
        if target[0] == "global":
            body = target[1] if "=" in target[1] else f"{target[1]} = value"
        else:
            slot, member = target[1], target[2]
            body = f"params.layers[{slot}].{member if '=' in member else member + ' = value'}"
        arms.append(f"            {index} => {body},")
    return f"""//! Generated by tools/params.py, edit the table there.

use opendrum::layered_snare::{{Kind, Noise, Pre, LayeredSnare, LayeredSnareParams}};
use crate::{{play, Engine, Mapping, Param}};

impl Engine for LayeredSnare {{
    type Params = LayeredSnareParams;

    const PARAMS: &'static [Param] = &[
{params}
    ];

    // no device Pan, the track pans and every layer has its own
    const PANNING: usize = usize::MAX;

    fn set(params: &mut LayeredSnareParams, index: usize, value: f32) {{
        match index {{
{chr(10).join(arms)}
            _ => {{}}
        }}
    }}

    fn process_stereo(&mut self, params: &LayeredSnareParams, bpm: f32, left: &mut [f32], right: &mut [f32]) {{
        LayeredSnare::process_stereo(self, params, bpm, left, right)
    }}

    fn rest(&mut self) {{LayeredSnare::rest(self)}}

    crate::forward!(LayeredSnare, LayeredSnareParams, bpm);
}}
"""


if __name__ == "__main__":
    with open(os.path.join(ROOT, "schema.json"), "w") as file:
        file.write(json.dumps(schema(), indent=4) + "\n")
    with open(os.path.join(ROOT, "vendor/opendrum-device/src/layered_snare.rs"), "w") as file:
        file.write(rust())
    print(len(rows()), "parameters")
