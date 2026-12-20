import css from "./OpenDrumEditor.sass?inline"
import {DefaultObservableValue, EmptyExec, Func, int, isDefined, Option, Terminable} from "@opendaw/lib-std"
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
const capitalized = (title: string): string => `${title.charAt(0)}${title.slice(1).toLowerCase()}`

export namespace OpenDrumEditor {
    // a titled group of controls, one column of at most four parameters per entry in `columns`. With `tabs` it shows
    // one page at a time, page n (from 2) holds the parameters named with n appended ("tune" then "tune2", "tune3").
    // `picks` names a section with tabs, a column of buttons in front, one per row, chooses its page.
    export type Section = {
        readonly title: string
        readonly color: string
        readonly columns: ReadonlyArray<ReadonlyArray<string>>
        readonly tabs?: int
        readonly picks?: string
    }

    export type Value = Func<string, number>

    export type Construct = {
        readonly engine: OpenDrumSynth.Engine
        readonly contour?: Func<Value, OpenDrumSynth.Contour>
        readonly sections: ReadonlyArray<Section>
        // choice parameters that open a menu of these names when clicked
        readonly menus?: Readonly<Record<string, ReadonlyArray<string>>>
    }

    // an openDrum instrument's controls: the hit's picture, which plays the hit when pressed, and its sections
    export const create = (context: PluginEditorContext, {engine, contour, sections, menus}: Construct): HTMLElement => {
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
        const all: Array<PluginEditorContext.Parameter<number>> = []
        const keys: Map<PluginEditorContext.Parameter<number>, int> = new Map()
        const shown: Map<string, DefaultObservableValue<int>> = new Map(sections
            .filter(({tabs}) => (tabs ?? 1) > 1)
            .map(({title}) => [title, lifecycle.own(new DefaultObservableValue<int>(0))]))
        const columnCount = sections.reduce((column, {title, color, columns, tabs, picks}) => {
            const target = Option.wrap(picks)
                .flatMap(name => Option.wrap(sections.find(section => section.title === name)))
            const pickers: ReadonlyArray<HTMLElement> = target.mapOr(({title: name, tabs: count}) =>
                Option.wrap(shown.get(name)).mapOr(selected => Array.from({length: count ?? 1}, (_unused, row) => (
                    <div className={Html.buildClassList("control", "pick", `column-${column}`, `row-${row}`)}>
                        {factory.radioGroup(selected, [{value: row, label: `${capitalized(name)} ${row + 1}`}],
                            {className: "pill"})}
                    </div>
                )), []), [])
            const start = column + (pickers.length > 0 ? 1 : 0)
            const span = columns.length + start - column
            const pageCount = Math.max(1, tabs ?? 1)
            const pages: ReadonlyArray<Array<HTMLElement>> = Array.from({length: pageCount}, () => [])
            pages.forEach((controls, index) => {
                const suffix = pageCount > 1 ? String(index + 1) : ""
                columns.forEach((names, offset) => names.slice(0, Rows).forEach((name, row) => {
                    const paged = index === 0 ? name : `${name}${suffix}`
                    const parameter = parameters.number(paged)
                    all.push(parameter)
                    keys.set(parameter, parameters.key(paged))
                    controls.push(controlOf(parameter, paged, title, suffix, start + offset, row))
                }))
            })
            const head: HTMLElement = <h3 className={`head from-${column} span-${span} color-${color}`}>{title}</h3>
            Option.wrap(shown.get(title)).ifSome(selected => lifecycle.own(selected.catchupAndSubscribe(owner => {
                const current = owner.getValue()
                head.textContent = `${title} ${current + 1}`
                pages.forEach((controls, index) =>
                    controls.forEach(control => control.classList.toggle("hidden", index !== current)))
            })))
            groups.push(<section className={`from-${column} span-${span} color-${color}`}/>, head, ...pickers,
                ...pages.flat())
            return column + span
        }, 0)
        const now: Value = name => parameters.number(name).getControlledValue()
        const ordered = [...all].sort((first, second) => (keys.get(first) ?? 0) - (keys.get(second) ?? 0))
        const tempo = OpenDrumSynth.followsTempo(engine)
        const state: {
            picture: Option<OpenDrumSynth.Picture>, positions: Float32Array, showing: boolean,
            renderer: Option<Promise<OpenDrumSynth.Renderer>>, rendering: boolean, outdated: boolean,
            requested: string, retried: boolean, stale: boolean
        } = {
            picture: Option.None, positions: new Float32Array([-1]), showing: false, renderer: Option.None,
            rendering: false, outdated: false, requested: "", retried: false, stale: false
        }
        const display = factory.canvas(({context: graphics, width, height, devicePixelRatio}) => {
            graphics.clearRect(0, 0, width, height)
            state.picture.ifSome(current =>
                OpenDrumDisplay.paint(graphics, width, height, devicePixelRatio, current, state.positions, theme))
        })
        const canvas = display.element
        const request = (): OpenDrumSynth.Request =>
            ({engine, values: ordered.map(parameter => parameter.getControlledValue()),
                bpm: tempo ? project.tempoAt(project.position.getValue()) : 120,
                contour: Option.wrap(contour).map(follow => follow(now))})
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
            const key = OpenDrumSynth.keyOf(next)
            if (key === state.requested) {return}
            state.requested = key
            state.rendering = true
            state.outdated = false
            obtain()
                .then(loaded => loaded.picture(next, closing.signal))
                .then(result => {
                    state.retried = false
                    state.picture = Option.wrap(result)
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
        all.forEach(parameter => lifecycle.own(parameter.subscribe(scheduled.request)))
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
