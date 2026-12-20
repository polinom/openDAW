import css from "./OpenDrumEditor.sass?inline"
import {DefaultObservableValue, EmptyExec, Func, int, isDefined, Option, Provider, Terminable} from "@opendaw/lib-std"
import {createElement} from "@opendaw/lib-jsx"
import {deferNextFrame, Events, Html} from "@opendaw/lib-dom"
import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {DefaultFactory} from "@opendaw/plugin-ui"
import {OpenDrumSynth} from "./OpenDrumSynth"
import {OpenDrumDisplay} from "./OpenDrumDisplay"

const className = Html.adoptStyleSheet(css, "OpenDrumEditor")

// the device's playheads, a second per sounding hit
const PositionsKey = 1001
const Rows = 4
const PlayModes: ReadonlyArray<string> = ["Mono", "Poly", "Gate"]

export namespace OpenDrumEditor {
    // a titled group of controls, one column of at most four parameters per entry in `columns`. A `paged` section
    // shows the chosen page, page n (from 2) holds the parameters named with n appended ("tune" then "tune2"), a
    // `picks` section has a column of buttons in front, one per row, that choose the page.
    export type Section = {
        readonly title: string
        readonly color: string
        readonly columns: ReadonlyArray<ReadonlyArray<string>>
        readonly paged?: boolean
        readonly picks?: boolean
    }

    // pages of parameters, a colour each, a button reads "`label` n", a paged head names the choice of `named`. With
    // `solo` the display draws the chosen page alone over the hit: the other pages' `level` and the `mute`s at 0.
    export type Pages = {
        readonly label: string
        readonly colors: ReadonlyArray<PluginEditorContext.ColorName>
        readonly named?: string
        readonly solo?: {readonly level: string, readonly mute: ReadonlyArray<string>}
        // switches of every page beside its button ("M" for "mute", "mute2"), off in the display's page alone
        readonly toggles?: ReadonlyArray<{readonly name: string, readonly label: string}>
    }

    export type Value = Func<string, number>

    export type Construct = {
        readonly engine: OpenDrumSynth.Engine
        readonly contour?: Func<Value, OpenDrumSynth.Contour>
        readonly sections: ReadonlyArray<Section>
        readonly pages?: Pages
        // choice parameters that open a menu of these names when clicked
        readonly menus?: Readonly<Record<string, ReadonlyArray<string>>>
    }

    // an openDrum instrument's controls: the hit's picture, which plays the hit when pressed, and its sections
    export const create = (context: PluginEditorContext,
                           {engine, contour, sections, pages, menus}: Construct): HTMLElement => {
        const {lifecycle, parameters, ui, project, theme} = context
        const factory = DefaultFactory.of(context)
        // "Noise Decay" shows as "Decay" under NOISE, "Tune 2" as "Tune" on the second page
        const shortName = (name: string, title: string, page: string): string => {
            const unpaged = page.length > 0 && name.endsWith(` ${page}`) ? name.slice(0, -(page.length + 1)) : name
            const titled = unpaged.toLowerCase().startsWith(`${title.toLowerCase()} `)
            return titled ? unpaged.slice(title.length + 1) : unpaged
        }
        const controlOf = (parameter: PluginEditorContext.Parameter<number>, name: string, title: string, page: string,
                           column: int, row: int): HTMLElement => {
            const menu = name === "play" ? PlayModes : menus?.[name]
            return (
                <div className={Html.buildClassList("control", `column-${column}`, `row-${row}`)}>
                    <h3>{shortName(parameter.name, title, page)}</h3>
                    {factory.parameterLabel(parameter, isDefined(menu) ? {menu} : undefined)}
                </div>
            )
        }
        const groups: Array<Element> = []
        // every value the picture is rendered from, numbers and switches (as 0 or 1)
        const inputs: Array<{ readonly key: int, readonly name: string, readonly value: Provider<number>,
            readonly parameter: PluginEditorContext.Parameter<number> | PluginEditorContext.Parameter<boolean> }> = []
        const number = (name: string): PluginEditorContext.Parameter<number> => {
            const parameter = parameters.number(name)
            inputs.push({key: parameters.key(name), name, value: () => parameter.getControlledValue(), parameter})
            return parameter
        }
        const toggle = (name: string): PluginEditorContext.Parameter<boolean> => {
            const parameter = parameters.boolean(name)
            inputs.push({key: parameters.key(name), name, value: () => parameter.getControlledValue() ? 1.0 : 0.0,
                parameter})
            return parameter
        }
        const colors = pages?.colors ?? []
        const label = pages?.label ?? ""
        const chosen = lifecycle.own(new DefaultObservableValue<int>(0))
        const suffixOf = (page: int): string => colors.length > 1 ? String(page + 1) : ""
        const pagedName = (name: string, page: int): string => page === 0 ? name : `${name}${suffixOf(page)}`
        const paint = (element: HTMLElement, from: string, to: string): void => {
            element.classList.remove(`color-${from}`, ...colors.map(name => `color-${name}`))
            element.classList.add(`color-${to}`)
        }
        const columnCount = sections.reduce((column, {title, color, columns, paged, picks}) => {
            const pickers: ReadonlyArray<HTMLElement> = picks === true ? colors.map((pageColor, row) => (
                <div className={Html.buildClassList("control", "pick", `column-${column}`, `row-${row}`)}>
                    {factory.radioGroup(chosen, [{value: row, label: `${label} ${row + 1}`}],
                        {className: "pill", color: pageColor, activeColor: pageColor})}
                </div>
            )) : []
            const switches: ReadonlyArray<HTMLElement> = picks === true && (pages?.toggles ?? []).length > 0
                ? colors.map((pageColor, row) => (
                    <div className={Html.buildClassList("control", "switches",
                        `column-${column + columns.length + 1}`, `row-${row}`)}>
                        {(pages?.toggles ?? []).map(({name, label: text}) => factory.checkbox(
                            toggle(pagedName(name, row)), text, {activeColor: pageColor, className: "switch"}))}
                    </div>
                )) : []
            const start = column + (pickers.length > 0 ? 1 : 0)
            const span = columns.length + start - column + (switches.length > 0 ? 1 : 0)
            const pageCount = paged === true ? Math.max(1, colors.length) : 1
            const controls: ReadonlyArray<Array<HTMLElement>> = Array.from({length: pageCount}, () => [])
            controls.forEach((page, index) => columns.forEach((names, offset) =>
                names.slice(0, Rows).forEach((name, row) => {
                    const paging = pageCount > 1 ? suffixOf(index) : ""
                    const parameter = number(pagedName(name, index))
                    page.push(controlOf(parameter, pagedName(name, index), title, paging, start + offset, row))
                })))
            const frame: HTMLElement = <section className={`from-${column} span-${span} color-${color}`}/>
            const head: HTMLElement = <h3 className={`head from-${column} span-${span} color-${color}`}>{title}</h3>
            if (pageCount > 1) {
                const caption = (): void => {
                    const page = chosen.getValue()
                    const named = Option.wrap(pages?.named).map(name => {
                        const value = Math.round(parameters.number(pagedName(name, page)).getControlledValue())
                        return ` · ${menus?.[pagedName(name, page)]?.[value] ?? ""}`
                    }).unwrapOrElse("")
                    head.textContent = `${title} ${page + 1}${named}`
                }
                Option.wrap(pages?.named).ifSome(name => controls.forEach((_page, index) =>
                    lifecycle.own(parameters.number(pagedName(name, index)).subscribe(caption))))
                lifecycle.own(chosen.catchupAndSubscribe(owner => {
                    const current = owner.getValue()
                    caption()
                    paint(frame, color, colors[current] ?? color)
                    paint(head, color, colors[current] ?? color)
                    controls.forEach((page, index) =>
                        page.forEach(control => control.classList.toggle("hidden", index !== current)))
                }))
            }
            groups.push(frame, head, ...pickers, ...controls.flat(), ...switches)
            return column + span
        }, 0)
        const now: Value = name => parameters.number(name).getControlledValue()
        const ordered = [...inputs].sort((first, second) => first.key - second.key)
        const tempo = OpenDrumSynth.followsTempo(engine)
        const state: {
            picture: Option<OpenDrumSynth.Picture>, layer: Option<OpenDrumDisplay.Layer>, positions: Float32Array,
            showing: boolean,
            renderer: Option<Promise<OpenDrumSynth.Renderer>>, rendering: boolean, outdated: boolean,
            requested: string, retried: boolean, stale: boolean
        } = {
            picture: Option.None, layer: Option.None, positions: new Float32Array([-1]), showing: false,
            renderer: Option.None,
            rendering: false, outdated: false, requested: "", retried: false, stale: false
        }
        const display = factory.canvas(({context: graphics, width, height, devicePixelRatio}) => {
            graphics.clearRect(0, 0, width, height)
            state.picture.ifSome(current =>
                OpenDrumDisplay.paint(graphics, width, height, devicePixelRatio, current, state.positions, theme,
                    state.layer))
        })
        const canvas = display.element
        const request = (): OpenDrumSynth.Request =>
            ({engine, values: ordered.map(input => input.value()),
                bpm: tempo ? project.tempoAt(project.position.getValue()) : 120,
                contour: Option.wrap(contour).map(follow => follow(now))})
        // the chosen page alone, Option.None without `solo`
        const soloRequest = (): Option<OpenDrumSynth.Request> => Option.wrap(pages?.solo).map(({level, mute}) => {
            const page = chosen.getValue()
            const others = colors.map((_color, index) => pagedName(level, index))
                .filter(name => name !== pagedName(level, page))
            const switches = (pages?.toggles ?? [])
                .flatMap(({name}) => colors.map((_color, index) => pagedName(name, index)))
            const silent = new Set([...mute, ...others, ...switches])
            const values = ordered.map(input => silent.has(input.name) ? 0.0 : input.value())
            return {...request(), values}
        })
        const closing = new AbortController()
        const obtain = (): Promise<OpenDrumSynth.Renderer> => {
            if (state.renderer.isEmpty()) {
                const started = OpenDrumSynth.start(context)
                started.catch(() => state.renderer = Option.None)
                state.renderer = Option.wrap(started)
            }
            return state.renderer.unwrap("renderer")
        }
        const update = (): void => {
            if (state.stale) {return}
            if (state.rendering) {
                state.outdated = true
                return
            }
            const next = request()
            const solo = soloRequest()
            const key = `${OpenDrumSynth.keyOf(next)}|${solo.mapOr(OpenDrumSynth.keyOf, "")}`
            if (key === state.requested) {return}
            state.requested = key
            state.rendering = true
            state.outdated = false
            obtain()
                .then(loaded => Promise.all([loaded.picture(next, closing.signal), solo.match({
                    none: () => Promise.resolve(Option.None),
                    some: alone => loaded.picture(alone, closing.signal).then(picture => Option.wrap(picture))
                })]))
                .then(([result, alone]) => {
                    state.retried = false
                    state.picture = Option.wrap(result)
                    state.layer = alone.map(picture => ({picture, color: colors[chosen.getValue()] ?? "blue"}))
                    display.update()
                }, (error: unknown) => {
                    state.requested = ""
                    if (closing.signal.aborted) {return}
                    if (error instanceof Error && error.message === OpenDrumSynth.OutOfDate) {
                        state.stale = true
                        console.warn(`openDrum display: ${OpenDrumSynth.OutOfDate}`)
                        return
                    }
                    console.debug("openDrum display", error)
                    state.renderer.ifSome(started => started.then(loaded => loaded.terminate(), EmptyExec))
                    state.renderer = Option.None
                    if (!state.retried) {
                        state.retried = true
                        state.outdated = true
                    }
                })
                .finally(() => {
                    state.rendering = false
                    if (state.outdated && !closing.signal.aborted) {scheduled.request()}
                })
        }
        const scheduled = lifecycle.own(deferNextFrame(update))
        inputs.forEach(({parameter}) => lifecycle.own(parameter.subscribe(scheduled.request)))
        lifecycle.own(chosen.subscribe(scheduled.request))
        if (tempo) {
            lifecycle.own(project.subscribeToTempo(scheduled.request))
            lifecycle.own(project.position.subscribe(scheduled.request))
        }
        lifecycle.own(project.floats(PositionsKey, values => {
            const sounding = values[0] >= 0.0
            if (!sounding && !state.showing) {return}
            state.showing = sounding
            state.positions = values
            display.update()
        }))
        const audition: { playing: Terminable } = {playing: Terminable.Empty}
        const release = (): void => {
            audition.playing.terminate()
            audition.playing = Terminable.Empty
        }
        lifecycle.ownAll(
            Terminable.create(release),
            Events.subscribe(canvas, "pointerdown", (event: PointerEvent) => {
                canvas.setPointerCapture(event.pointerId)
                release()
                audition.playing = project.audition(project.padKey().unwrapOrElse(60), 1.0)
            }),
            Events.subscribe(canvas, "pointerup", release),
            Events.subscribe(canvas, "lostpointercapture", release),
            ui.tooltip(canvas, () => "Press to play the hit"))
        lifecycle.own({
            terminate: () => {
                closing.abort()
                state.renderer.ifSome(started => started.then(loaded => loaded.terminate(), EmptyExec))
            }
        })
        update()
        const element: HTMLElement = (
            <div className={className}>
                <header>{canvas}</header>
                {groups}
            </div>
        )
        element.style.setProperty("--columns", String(columnCount))
        return element
    }
}
