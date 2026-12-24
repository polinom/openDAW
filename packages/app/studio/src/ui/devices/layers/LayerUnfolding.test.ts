import {describe, expect, it, vi} from "vitest"
import {Nullable, Option, Terminable, UUID} from "@opendaw/lib-std"
import {AudioCompositeAdapter, DeviceBoxAdapter, DeviceHost, Devices, InstrumentFactories, ProjectSkeleton} from "@opendaw/studio-adapters"
import type {Project} from "@opendaw/studio-core"
import {LayerUnfolding} from "./LayerUnfolding"

vi.hoisted(() => {
    if (Reflect.get(globalThis, "AudioWorkletNode") === undefined) {Reflect.set(globalThis, "AudioWorkletNode", class {})}
})

const sampleManager = () => ({
    getOrCreate: (uuid: UUID.Bytes) => ({
        get data() {return Option.None}, get peaks() {return Option.None}, get uuid() {return uuid},
        get state() {return {type: "idle"} as const}, invalidate() {}, subscribe: () => Terminable.Empty
    }), record: () => {}, invalidate: () => {}, remove: () => {}, register: () => Terminable.Empty
})

const setup = async () => {
    const {Project, EffectFactories: {AudioNamed}} = await import("@opendaw/studio-core")
    const project: Project = Project.fromSkeleton({
        audioContext: undefined, audioWorklets: undefined, sampleManager: sampleManager(),
        soundfontManager: undefined, sampleService: undefined, soundfontService: undefined
    } as never, ProjectSkeleton.empty({createDefaultUser: true, createOutputMaximizer: false}))
    const {audioUnitBox} = project.editing.modify(() => project.api.createInstrument(InstrumentFactories.Vaporisateur)).unwrap()
    const host = project.boxAdapters.adapterFor(audioUnitBox, Devices.isHost)
    const field = DeviceHost.chainFieldOf(host, "audio").unwrap()
    const [bands, delay, stereo] = project.editing.modify(() =>
        [AudioNamed.FrequencySplit, AudioNamed.Delay, AudioNamed.StereoComposite]
            .map((factory, index) => project.api.insertEffect(field, factory, index))).unwrap()
        .map(box => project.boxAdapters.adapterFor(box, Devices.isAny))
    const shown = (unfolding: LayerUnfolding): Nullable<DeviceBoxAdapter> => unfolding.unfoldedOf(host).unwrapOrNull()
    return {project, AudioNamed, host, bands, delay, stereo, shown}
}

describe("LayerUnfolding", () => {
    it("shows one split per chain and folds it again", async () => {
        const {bands, stereo, shown} = await setup()
        const unfolding = new LayerUnfolding()
        expect(shown(unfolding)).toBe(null)
        unfolding.toggle(bands)
        expect(shown(unfolding)).toBe(bands)
        unfolding.toggle(stereo)
        expect(shown(unfolding)).toBe(stereo)
        expect(unfolding.isUnfolded(bands)).toBe(false)
        unfolding.toggle(stereo)
        expect(shown(unfolding)).toBe(null)
    })

    it("follows the selected split only while the chain is unfolded", async () => {
        const {bands, delay, stereo, shown} = await setup()
        const unfolding = new LayerUnfolding()
        unfolding.follow(stereo)
        expect(shown(unfolding)).toBe(null)
        unfolding.toggle(bands)
        unfolding.follow(delay)
        expect(shown(unfolding)).toBe(bands)
        unfolding.follow(stereo)
        expect(shown(unfolding)).toBe(stereo)
    })

    it("keeps a nested split unfolded on its own", async () => {
        const {project, AudioNamed, bands, stereo, shown} = await setup()
        const cell = project.boxAdapters.adapterFor(bands.box, AudioCompositeAdapter).entries.adapters()[0]
        const nested = project.boxAdapters.adapterFor(project.editing.modify(() =>
            project.api.insertEffect(cell.box.audioEffects, AudioNamed.MidSideComposite, 0)).unwrap(), Devices.isAny)
        const unfolding = new LayerUnfolding()
        unfolding.toggle(bands)
        unfolding.toggle(nested)
        unfolding.follow(stereo)
        unfolding.follow(bands)
        expect(shown(unfolding)).toBe(bands)
        expect(unfolding.unfoldedOf(cell).unwrap()).toBe(nested)
    })

    it("shows nothing for a deleted split until it is back", async () => {
        const {project, bands, shown} = await setup()
        const unfolding = new LayerUnfolding()
        unfolding.toggle(bands)
        project.editing.modify(() => bands.box.delete())
        expect(shown(unfolding)).toBe(null)
        project.editing.undo()
        expect(shown(unfolding)?.uuid).toEqual(bands.uuid)
    })
})
