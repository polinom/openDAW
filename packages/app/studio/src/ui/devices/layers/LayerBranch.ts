import css from "./LayerBranch.sass?inline"
import {Func, isInstanceOf, MutableObservableOption, Option, Terminable, Terminator, UUID} from "@opendaw/lib-std"
import {AnimationFrame, Html} from "@opendaw/lib-dom"
import {JsxValue} from "@opendaw/lib-jsx"
import {DeviceBoxAdapter, DeviceHost} from "@opendaw/studio-adapters"
import {StudioService} from "@/service/StudioService"
import {CompositeOverviewRows} from "@/ui/composite-overview/CompositeOverviewRows"
import {LayerUnfolding} from "@/ui/devices/layers/LayerUnfolding"

const className = Html.adoptStyleSheet(css, "LayerBranch")

export class LayerBranch implements Terminable {
    readonly element: HTMLElement

    readonly #terminator: Terminator
    readonly #rowsLifecycle: Terminator
    readonly #shown: MutableObservableOption<DeviceBoxAdapter>
    readonly #service: StudioService
    readonly #host: DeviceHost
    readonly #rack: HTMLElement
    readonly #editorOf: Func<UUID.Bytes, Option<JsxValue>>

    constructor(service: StudioService,
                host: DeviceHost,
                rack: HTMLElement,
                editorOf: Func<UUID.Bytes, Option<JsxValue>>) {
        this.#service = service
        this.#host = host
        this.#rack = rack
        this.#editorOf = editorOf
        this.#terminator = new Terminator()
        this.#rowsLifecycle = this.#terminator.own(new Terminator())
        this.#shown = new MutableObservableOption<DeviceBoxAdapter>()
        this.element = document.createElement("div")
        this.element.classList.add(className, "hidden")
        this.element.toggleAttribute("data-layer-branch", true)
        this.#terminator.ownAll(
            service.layerUnfolding.subscribe(() => {if (this.update()) {this.#reveal()}}),
            Html.watchResize(rack, () => this.#align()),
            {terminate: () => this.element.remove()}
        )
    }

    // true if another composite's layers are shown now
    update(): boolean {
        if (!this.#host.box.isAttached()) {return false}
        const next = this.#service.layerUnfolding.unfoldedOf(this.#host)
        const changed = next.unwrapOrNull() !== this.#shown.unwrapOrNull()
        if (changed) {
            this.#rowsLifecycle.terminate()
            Html.empty(this.element)
            this.#shown.wrapOption(next)
            this.element.classList.toggle("hidden", next.isEmpty())
            next.ifSome(composite => LayerUnfolding.cellsOf(composite).ifSome(cells => {
                this.element.classList.toggle("instrument", composite.type === "instrument")
                this.#rowsLifecycle.own(CompositeOverviewRows.install({
                    service: this.#service, composite, cells, container: this.element
                }))
            }))
        }
        this.#align()
        return changed && next.nonEmpty()
    }

    terminate(): void {this.#terminator.terminate()}

    #align(): void {
        this.#shown.flatMap(composite => this.#editorOf(composite.uuid)).ifSome(editor => {
            if (!isInstanceOf(editor, Element) || !editor.isConnected) {return}
            const offset = editor.getBoundingClientRect().left - this.#rack.getBoundingClientRect().left
            this.element.style.setProperty("--branch-offset", `${Math.round(offset)}px`)
        })
    }

    // the panel takes its new height in the frame after the rows are in place
    #reveal(): void {
        AnimationFrame.once(() => AnimationFrame.once(() =>
            Option.wrap(this.element.firstElementChild).ifSome(row => row.scrollIntoView({block: "nearest", inline: "nearest"}))))
    }
}
