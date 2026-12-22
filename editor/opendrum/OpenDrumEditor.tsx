import css from "./OpenDrumEditor.sass?inline"
import {
    tryCatch, clamp, DefaultObservableValue, EmptyExec, Exec, Func, int, isAbsent, isDefined, Option, Optional, Provider, Subscription,
    Terminable
} from "@opendaw/lib-std"
import {createElement} from "@opendaw/lib-jsx"
import {deferNextFrame, Events, Html} from "@opendaw/lib-dom"
import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {DefaultFactory} from "@opendaw/plugin-ui"
import {OpenDrumSynth} from "./OpenDrumSynth"
import {OpenDrumDisplay} from "./OpenDrumDisplay"
import {OpenDrumPitch} from "./OpenDrumPitch"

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
        // the switches that silence a page, a silent page's row and controls are dimmed
        readonly silence?: {readonly mute: string, readonly solo: string}
        // switches of every page beside its button ("mute", "mute2"), an icon each, off in the display's page alone
        readonly toggles?: ReadonlyArray<{
            readonly name: string, readonly label: string, readonly icon?: string, readonly text?: string,
            readonly activeColor: PluginEditorContext.ColorName
        }>
    }

    export type Value = Func<string, number>

    export type Construct = {
        readonly engine: OpenDrumSynth.Engine
        readonly contour?: Func<Value, OpenDrumSynth.Contour>
        readonly sections: ReadonlyArray<Section>
        readonly pages?: Pages
        // choice parameters that open a menu of these names when clicked
        readonly menus?: Readonly<Record<string, ReadonlyArray<string>>>
        // frequency ratios shown in Hz as they sound at C3, the Hz at a ratio of 1 read from the current values
        readonly pitches?: Readonly<Record<string, Func<Value, number>>>
        // boolean parameters shown as a switch with this text
        readonly switches?: Readonly<Record<string, string>>
        // a string field naming the controls that change every page at once, chosen on a right click
        readonly linked?: string
    }

    // an openDrum instrument's controls: the hit's picture, which plays the hit when pressed, and its sections
    export const create = (context: PluginEditorContext,
                           {engine, contour, sections, pages, menus, pitches, switches: switchTexts, linked}: Construct): HTMLElement => {
        const {lifecycle, parameters, fields, ui, project, theme} = context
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
            const pitch = pitches?.[name]
            const family = families.get(name)
            const together = (): boolean => isDefined(family) && isLinked(family[0])
            const plain = (): HTMLElement => factory.parameterLabel(parameter, isDefined(menu) ? {menu} : undefined)
            const label = isDefined(pitch) ? guarded(() => pitchOf(parameter, () => pitch(now), together, family ?? [name]), plain)
                : plain()
            const heading: HTMLElement = <h3>{shortName(parameter.name, title, page)}</h3>
            const control: HTMLElement = (
                <div className={Html.buildClassList("control", isDefined(menu) && "menu", `column-${column}`, `row-${row}`)}>
                    {heading}
                    {label}
                </div>
            )
            if (isAbsent(family) || linksOf.isEmpty()) {return control}
            const wired = tryCatch(() => wire(control, heading, label, parameter, family, menu, pitch, together, title, page))
            if (wired.status === "failure") {console.warn("openDrum: no linked controls here", wired.error)}
            return control
        }
        // a host without some of the newer calls (an older studio, a preview) still gets every control, unlinked
        const guarded = (primary: Provider<HTMLElement>, fallback: Provider<HTMLElement>): HTMLElement => {
            const result = tryCatch(primary)
            if (result.status === "success") {return result.value}
            console.warn("openDrum: a control falls back", result.error)
            return fallback()
        }
        const wire = (control: HTMLElement, heading: HTMLElement, label: HTMLElement,
                      parameter: PluginEditorContext.Parameter<number>, family: ReadonlyArray<string>,
                      menu: Optional<ReadonlyArray<string>>, pitch: Optional<Func<Value, number>>,
                      together: Provider<boolean>, title: string, page: string): void => {
            const links = linksOf.unwrap("links")
            if (isAbsent(pitch)) {
                const joint = jointOf(parameter, family, menu)
                control.appendChild(joint)
                lifecycle.own(links.catchupAndSubscribe(() => {
                    label.classList.toggle("hidden", together())
                    joint.classList.toggle("hidden", !together())
                }))
            }
            lifecycle.ownAll(
                links.catchupAndSubscribe(() => {
                    control.classList.toggle("linked", together())
                    heading.textContent = `${shortName(parameter.name, title, page)}${together() ? " \u21C6" : ""}`
                }),
                ui.contextMenu(control, () => [
                    {label: "Adjust This Layer Only", checked: !together(), action: () => link(family[0], false)},
                    {label: "Adjust All Layers Together", checked: together(), action: () => link(family[0], true)}
                ]))
        }
        // the same control changing every page: a choice sets them all, a number moves them all by the same amount
        const jointOf = (parameter: PluginEditorContext.Parameter<number>, family: ReadonlyArray<string>,
                         menu: Optional<ReadonlyArray<string>>): HTMLElement => {
            const members = family.map(member => parameters.number(member))
            const observe = (observer: Exec): Subscription => project.subscribeToUpdates(observer)
            const label = isDefined(menu)
                ? factory.choiceLabel({
                    names: menu, get: () => Math.round(parameter.getValue()),
                    set: index => members.forEach(member => member.setValue(index))
                }, observe)
                : factory.valueLabel({
                    min: 0.0, max: 1.0, step: 0.005,
                    print: unit => {
                        const {value, unit: suffix} = parameter.stringMapping.x(parameter.valueMapping.y(unit))
                        return [value, suffix]
                    },
                    parse: text => {
                        const result = parameter.stringMapping.y(text)
                        return result.type === "unitValue" ? result.value
                            : result.type === "explicit" ? parameter.valueMapping.x(result.value) : undefined
                    },
                    get: () => parameter.getUnitValue(),
                    set: unit => {
                        const delta = unit - parameter.getUnitValue()
                        members.forEach(member => member.setUnitValue(clamp(member.getUnitValue() + delta, 0.0, 1.0)))
                    }
                }, observe)
            return ui.parameter(label, parameter, {change: false})
        }
        const now: Value = name => parameters.number(name).getControlledValue()
        // a ratio shown in Hz at C3, dragged in tenths of a semitone, typed in Hz or as a note, `together` moves the family
        const pitchOf = (parameter: PluginEditorContext.Parameter<number>, base: Provider<number>,
                         together: Provider<boolean>, family: ReadonlyArray<string>): HTMLElement => {
            const [low, high] = [parameter.valueMapping.y(0.0), parameter.valueMapping.y(1.0)]
            const label = factory.valueLabel({
                min: 12 * Math.log2(low), max: 12 * Math.log2(high), step: 0.1,
                print: semitones => OpenDrumPitch.hertz(base() * Math.pow(2, semitones / 12)),
                parse: text => Option.wrap(OpenDrumPitch.parse(text))
                    .map(hertz => 12 * Math.log2(clamp(hertz / base(), low, high))).unwrapOrUndefined(),
                get: () => 12 * Math.log2(parameter.getValue()),
                set: semitones => {
                    const ratio = clamp(Math.pow(2, semitones / 12), low, high) / parameter.getValue()
                    const members = together() ? family.map(member => parameters.number(member)) : [parameter]
                    members.forEach(member => member.setValue(clamp(member.getValue() * ratio, low, high)))
                }
            }, observer => project.subscribeToUpdates(observer))
            const hint = (): void => {label.title = `${OpenDrumPitch.print(base() * parameter.getValue())[0]} at C3`}
            lifecycle.own(project.subscribeToUpdates(hint))
            hint()
            return ui.parameter(label, parameter, {change: false})
        }
        // every name of a paged or picked control to the names of the same control on every page
        const families = new Map<string, ReadonlyArray<string>>()
        const pageColors = pages?.colors ?? []
        sections.forEach(({columns, paged, picks}) => {
            const lists = paged === true && pageColors.length > 1
                ? columns.flat().map(name => pageColors.map((_color, index) =>
                    index === 0 ? name : `${name}${index + 1}`))
                : picks === true ? columns : []
            lists.forEach(list => list.forEach(name => families.set(name, list)))
        })
        const linksOf = Option.wrap(linked).flatMap(name => Option.tryCatch(() => {
            const field = fields.string(name)
            return {
                catchupAndSubscribe: (observer: Exec): Subscription => field.catchupAndSubscribe(observer),
                names: (): ReadonlyArray<string> => field.getValue().split(",").filter(entry => entry.length > 0)
            }
        }))
        const isLinked = (base: string): boolean => linksOf.mapOr(entry => entry.names().includes(base), false)
        const link = (base: string, on: boolean): void => Option.wrap(linked).ifSome(name => context.edit(() => {
            const others = linksOf.mapOr(entry => entry.names(), []).filter(entry => entry !== base)
            fields.string(name).setValue((on ? [...others, base] : others).join(","))
        }))
        const groups: Array<Element> = []
        const dimmed: Array<{ readonly row: int, readonly element: HTMLElement }> = []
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
                        {(pages?.toggles ?? []).map(({name, label: tip, icon, text, activeColor}) => {
                            const parameter = toggle(pagedName(name, row))
                            return guarded(() => factory.checkbox(parameter, isDefined(icon) ? {icon} : text ?? tip,
                                {activeColor, tooltip: tip, className: "switch"}), () => factory.parameterLabel(parameter))
                        })}
                    </div>
                )) : []
            const start = column + (pickers.length > 0 ? 1 : 0)
            const span = columns.length + start - column + (switches.length > 0 ? 1 : 0)
            // the chosen row's band, pointing at the paged section it opens
            const links: ReadonlyArray<HTMLElement> = pickers.map((_picker, row) => (
                <div className={`link from-${column} span-${span} row-${row} color-${colors[row]}`}/>
            ))
            if (links.length > 0) {
                lifecycle.own(chosen.catchupAndSubscribe(owner => links.forEach((link, row) =>
                    link.classList.toggle("hidden", row !== owner.getValue()))))
            }
            const pageCount = paged === true ? Math.max(1, colors.length) : 1
            const controls: ReadonlyArray<Array<HTMLElement>> = Array.from({length: pageCount}, () => [])
            controls.forEach((page, index) => columns.forEach((names, offset) =>
                names.slice(0, Rows).forEach((name, row) => {
                    const paging = pageCount > 1 ? suffixOf(index) : ""
                    const text = switchTexts?.[name]
                    if (isDefined(text)) {
                        const parameter = toggle(pagedName(name, index))
                        page.push(
                            <div className={Html.buildClassList("control", "switch", `column-${start + offset}`, `row-${row}`)}>
                                <h3>{shortName(parameter.name, title, paging)}</h3>
                                {guarded(() => factory.checkbox(parameter, text, {activeColor: color === "gray" ? "orange" : "yellow"}),
                                    () => factory.parameterLabel(parameter))}
                            </div>
                        )
                        return
                    }
                    const parameter = number(pagedName(name, index))
                    page.push(controlOf(parameter, pagedName(name, index), title, paging, start + offset, row))
                })))
            const frame: HTMLElement = <section className={Html.buildClassList(`from-${column}`, `span-${span}`,
                `color-${color}`, pageCount > 1 && "paged")}/>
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
            if (picks === true) {
                // a press anywhere in a row chooses its page
                const rows: ReadonlyArray<ReadonlyArray<HTMLElement>> = colors.map((_color, row) => [
                    ...[pickers[row], switches[row]].filter(isDefined),
                    ...controls[0].filter(control => control.classList.contains(`row-${row}`))])
                rows.forEach((elements, row) => elements.forEach(element => {
                    lifecycle.own(Events.subscribe(element, "pointerdown", () => chosen.setValue(row), {capture: true}))
                    dimmed.push({row, element})
                }))
            } else if (pageCount > 1) {
                controls.forEach((page, index) => page.forEach(element => dimmed.push({row: index, element})))
            }
            groups.push(frame, ...links, head, ...pickers, ...controls.flat(), ...switches)
            return column + span
        }, 0)
        Option.wrap(pages?.silence).ifSome(({mute, solo}) => {
            const switchesOf = (name: string) => colors.map((_color, index) => parameters.boolean(pagedName(name, index)))
            const [mutes, solos] = [switchesOf(mute), switchesOf(solo)]
            const update = (): void => {
                const soloed = solos.some(entry => entry.getValue())
                const silent = colors.map((_color, index) =>
                    mutes[index].getValue() || (soloed && !solos[index].getValue()))
                dimmed.forEach(({row, element}) => element.classList.toggle("silent", silent[row] ?? false))
            }
            ;[...mutes, ...solos].forEach(entry => lifecycle.own(entry.subscribe(update)))
            update()
        })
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
