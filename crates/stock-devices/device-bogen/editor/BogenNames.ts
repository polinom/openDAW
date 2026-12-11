import {int} from "@opendaw/lib-std"

export namespace BogenNames {
    export type Instrument = {
        readonly name: string
        readonly group: string
        readonly notes: ReadonlyArray<int>
        readonly body: int
        readonly material: int
        readonly finger: number
        readonly mode: int
        readonly sympathetic: number
    }

    export const Strings = 6
    // WASM CONTRACT: the mode, material and body numbers of device-bogen
    export const Mono = 1
    export const Pizzicato = 3
    export const Tremolo = 1
    export const NoBody = 0
    const instrument = (group: string, name: string, notes: ReadonlyArray<int>, body: int, material: int, finger: number,
                        mode: int, sympathetic: number): Instrument => ({name, group, notes, body, material, finger, mode, sympathetic})
    // the construction of each instrument: strings and their tuning, body, string material, how the finger stops, how many bows
    export const Instruments: ReadonlyArray<Instrument> = [
        instrument("Violin Family", "Violin", [55, 62, 69, 76], 1, 0, 0.1, 0, 0.25),
        instrument("Violin Family", "Viola", [48, 55, 62, 69], 2, 0, 0.1, 0, 0.25),
        instrument("Violin Family", "Cello", [36, 43, 50, 57], 3, 0, 0.1, 0, 0.25),
        instrument("Violin Family", "Double Bass", [28, 33, 38, 43], 4, 0, 0.1, 0, 0.2),
        instrument("Violin Family", "Hardanger Fiddle", [57, 64, 69, 76], 1, 0, 0.1, 0, 0.9),
        instrument("Violin Family", "Viola da Gamba", [38, 43, 48, 52, 57, 62], 5, 1, 0.05, 0, 0.3),
        instrument("Huqin", "Erhu", [62, 69], 6, 0, 0.7, 1, 0.0),
        instrument("Huqin", "Gaohu", [67, 74], 7, 0, 0.7, 1, 0.0),
        instrument("Huqin", "Zhonghu", [55, 62], 8, 0, 0.7, 1, 0.0),
        instrument("Huqin", "Banhu", [69, 76], 9, 0, 0.6, 1, 0.0),
        instrument("Huqin", "Haegeum", [63, 70], 8, 3, 0.75, 1, 0.0),
        instrument("Central Asia", "Morin Khuur", [53, 58], 10, 4, 0.5, 1, 0.1),
        instrument("Central Asia", "Igil", [50, 57], 10, 4, 0.5, 1, 0.1),
        instrument("Central Asia", "Sarangi", [48, 55, 60], 11, 1, 0.8, 1, 0.8),
        instrument("Mediterranean", "Kemenche", [62, 69, 74], 12, 2, 0.8, 1, 0.1),
        instrument("Mediterranean", "Cretan Lyra", [62, 67, 69], 12, 0, 0.8, 1, 0.1),
        instrument("Mediterranean", "Rebab", [62, 69], 13, 1, 0.6, 1, 0.0),
        instrument("Mediterranean", "Rababa", [62], 13, 4, 0.6, 1, 0.0),
        instrument("Mediterranean", "Gusle", [62], 13, 4, 0.7, 1, 0.0),
        instrument("Japan", "Kokyu", [60, 65, 72], 13, 3, 0.6, 1, 0.1)
    ]
    export const Groups: ReadonlyArray<string> = Array.from(new Set(Instruments.map(({group}) => group)))

    export const stringPosition = (open: number, pitch: number): number => 1.0 - Math.pow(2.0, -(pitch - open) / 12.0)

    // the hair meets the string at this fraction from the bridge, mirrors `beta` in device-bogen
    export const contactPoint = (position: number): number => 0.02 * Math.pow(12.0, position)
}
