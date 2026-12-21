import {isDefined, Optional} from "@opendaw/lib-std"

export namespace OpenDrumPitch {
    const Names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
    const Flats: Readonly<Record<string, string>> = {Db: "C#", Eb: "D#", Gb: "F#", Ab: "G#", Bb: "A#"}

    // the note of a frequency (60 is C3, as on the keyboard) and its cents off that note
    export const print = (hertz: number): readonly [value: string, unit: string] => {
        const key = 69 + 12 * Math.log2(hertz / 440)
        const nearest = Math.round(key)
        const cents = Math.round((key - nearest) * 100)
        const name = `${Names[((nearest % 12) + 12) % 12]}${Math.floor(nearest / 12) - 2}`
        return [cents === 0 ? name : `${name} ${cents > 0 ? "+" : ""}${cents}`, ""]
    }

    // "4.04 kHz", "185 Hz", three digits
    export const hertz = (value: number): readonly [value: string, unit: string] =>
        value >= 1000 ? [(value / 1000).toPrecision(3), "kHz"] : [value.toPrecision(3), "Hz"]

    // a typed note ("C#7", "Bb6 -20") or frequency ("2400", "2.4k", "180 Hz") in Hz
    export const parse = (text: string): Optional<number> => {
        const trimmed = text.trim()
        const note = /^([A-Ga-g])([#b]?)\s*(-?\d+)\s*([+-]\d+)?$/.exec(trimmed)
        if (isDefined(note)) {
            const spelled = `${note[1].toUpperCase()}${note[2]}`
            const index = Names.indexOf(Flats[spelled] ?? spelled)
            if (index < 0) {return undefined}
            const key = (parseInt(note[3]) + 2) * 12 + index + parseInt(note[4] ?? "0") / 100
            return 440 * Math.pow(2, (key - 69) / 12)
        }
        const frequency = /^(\d+(?:[.,]\d+)?)\s*(k)?(?:hz)?$/i.exec(trimmed)
        if (isDefined(frequency)) {
            const hertz = parseFloat(frequency[1].replace(",", ".")) * (isDefined(frequency[2]) ? 1000 : 1)
            return hertz > 0 ? hertz : undefined
        }
        return undefined
    }
}
