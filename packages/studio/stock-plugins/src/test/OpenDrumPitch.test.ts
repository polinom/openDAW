import {describe, expect, it} from "vitest"
import {OpenDrumPitch} from "../../../../../crates/stock-devices/opendrum/opendrum/editor/OpenDrumPitch"

describe("OpenDrumPitch", () => {
    it("names a frequency as the keyboard does, 60 = C3 and A3 = 440 Hz", () => {
        expect(OpenDrumPitch.print(440)[0]).toBe("A3")
        expect(OpenDrumPitch.print(261.6256)[0]).toBe("C3")
        expect(OpenDrumPitch.print(185)[0]).toBe("F#2")
        expect(OpenDrumPitch.print(8080)[0]).toBe("B7 +39")
        expect(OpenDrumPitch.print(440 * Math.pow(2, -0.2 / 12))[0]).toBe("A3 -20")
    })
    it("prints a frequency in three digits", () => {
        expect(OpenDrumPitch.hertz(4040)).toEqual(["4.04", "kHz"])
        expect(OpenDrumPitch.hertz(185)).toEqual(["185", "Hz"])
        expect(OpenDrumPitch.hertz(46.25)).toEqual(["46.3", "Hz"])
    })
    it("reads notes and frequencies back", () => {
        expect(OpenDrumPitch.parse("A3")).toBeCloseTo(440, 6)
        expect(OpenDrumPitch.parse("c#4")).toBeCloseTo(554.365, 2)
        expect(OpenDrumPitch.parse("Db4")).toBeCloseTo(554.365, 2)
        expect(OpenDrumPitch.parse("A3 -20")).toBeCloseTo(440 * Math.pow(2, -0.2 / 12), 6)
        expect(OpenDrumPitch.parse("2.4k")).toBe(2400)
        expect(OpenDrumPitch.parse("180 Hz")).toBe(180)
        expect(OpenDrumPitch.parse("H2")).toBeUndefined()
        expect(OpenDrumPitch.parse("0")).toBeUndefined()
    })
    it("prints what it parses", () => {
        ["C-1", "F#2", "A#5", "B8 +12", "D7 -33"].forEach(text =>
            expect(OpenDrumPitch.print(OpenDrumPitch.parse(text) ?? 0)[0]).toBe(text))
    })
})
