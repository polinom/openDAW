import css from "./StringDisplay.sass?inline"
import {Arrays, int} from "@opendaw/lib-std"
import {createElement} from "@opendaw/lib-jsx"
import {Html} from "@opendaw/lib-dom"
import {MidiKeys} from "@opendaw/lib-dsp"
import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {DefaultFactory} from "@opendaw/plugin-ui"
import {BogenNames} from "./BogenNames"

const className = Html.adoptStyleSheet(css, "BogenStringDisplay")

const Margin = {top: 8, left: 22, right: 8, bottom: 8}
const Voices = 6

type Construct = {
    context: PluginEditorContext
}

export const StringDisplay = ({context}: Construct) => {
    const {lifecycle, parameters, project, theme, ui} = context
    const factory = DefaultFactory.of(context)
    const number = (path: string) => parameters.number(path)
    const notes = Arrays.create(index => number(`string${index + 1}`), BogenNames.Strings)
    const [strings, body, material, finger, mode, sympathetic, position, pressure] =
        ["strings", "body", "material", "finger", "mode", "sympathetic", "position", "pressure"].map(number)
    const count = () => strings.getControlledValue()
    const openNotes = (): ReadonlyArray<int> => notes.slice(0, count()).map(note => note.getControlledValue())
    const matches = (instrument: BogenNames.Instrument): boolean =>
        instrument.notes.length === count()
        && instrument.notes.every((note, index) => note === notes[index].getValue())
        && instrument.body === body.getValue() && instrument.material === material.getValue()
        && instrument.mode === mode.getValue()
        && Math.abs(instrument.finger - finger.getValue()) < 1.0e-3
        && Math.abs(instrument.sympathetic - sympathetic.getValue()) < 1.0e-3
    const choose = (instrument: BogenNames.Instrument) => context.edit(() => {
        strings.setValue(instrument.notes.length)
        instrument.notes.forEach((note, index) => notes[index].setValue(note))
        body.setValue(instrument.body)
        material.setValue(instrument.material)
        finger.setValue(instrument.finger)
        mode.setValue(instrument.mode)
        sympathetic.setValue(instrument.sympathetic)
    })
    const entries = (): ReadonlyArray<PluginEditorContext.MenuEntry> => BogenNames.Groups.map(group => ({
        label: group,
        children: () => BogenNames.Instruments.filter(instrument => instrument.group === group).map(instrument => ({
            label: instrument.name, checked: matches(instrument), action: () => choose(instrument)
        }))
    }))
    const name: HTMLElement = <span/>
    const chooser: HTMLElement = ui.parameter(factory.menuButton(name, entries,
        {tinyTriangle: true, colored: false, pointer: true}), strings, {change: false})
    lifecycle.own(ui.tooltip(chooser, () => "Sets the construction of an instrument: its strings and their tuning, body, string material, how the finger stops the string, one bow or one per string, and sympathetic strings"))
    const footer: HTMLElement = <div className="footer"/>
    const live = {levels: new Float32Array(Voices), pitches: new Float32Array(Voices).fill(-1), strings: new Float32Array(Voices)}
    const display = factory.canvas(({devicePixelRatio, context: graphics, width, height}) => {
        const open = openNotes()
        const top = Margin.top * devicePixelRatio
        const left = Margin.left * devicePixelRatio
        const right = width - Margin.right * devicePixelRatio
        const bottom = height - Margin.bottom * devicePixelRatio
        const bridge = right - 4 * devicePixelRatio
        const rows = open.length
        const order = open.map((note, index) => ({note, index})).sort((first, second) => second.note - first.note)
        const rowOf = (string: int) => order.findIndex(({index}) => index === string)
        const yOf = (row: int) => rows === 1 ? (top + bottom) / 2 : top + (bottom - top) * (row + 0.5) / rows
        const lowest = Math.min(...open)
        const bow = bridge - (bridge - left) * Math.min(0.45, 1.6 * BogenNames.contactPoint(position.getControlledValue()))
        const force = 0.3 + 0.7 * pressure.getControlledValue()
        graphics.fillStyle = theme.display(0.08 + 0.12 * force)
        graphics.fillRect(bow - 3 * devicePixelRatio, top - 4 * devicePixelRatio, 6 * devicePixelRatio, bottom - top + 8 * devicePixelRatio)
        graphics.fillStyle = theme.display(0.5)
        graphics.fillRect(left - 2 * devicePixelRatio, top - 4 * devicePixelRatio, 2 * devicePixelRatio, bottom - top + 8 * devicePixelRatio)
        graphics.fillRect(bridge, top - 4 * devicePixelRatio, 2 * devicePixelRatio, bottom - top + 8 * devicePixelRatio)
        graphics.font = theme.font(8 * devicePixelRatio)
        graphics.textBaseline = "middle"
        graphics.textAlign = "right"
        open.forEach((note, string) => {
            const y = yOf(rowOf(string))
            const level = Math.max(0.0, ...Arrays.create(voice => live.pitches[voice] >= 0 && live.strings[voice] === string ? live.levels[voice] : 0.0, Voices))
            const glow = Math.min(1.0, level * 8.0)
            graphics.strokeStyle = theme.display(0.45 + 0.55 * glow)
            graphics.lineWidth = devicePixelRatio * (0.8 + 1.2 * Math.min(1.0, (72 - note) / 36) + glow)
            graphics.beginPath()
            graphics.moveTo(left, y)
            graphics.lineTo(bridge, y)
            graphics.stroke()
            graphics.fillStyle = theme.display(0.7)
            graphics.fillText(MidiKeys.toFullString(note), left - 5 * devicePixelRatio, y)
        })
        graphics.fillStyle = theme.color("orange")
        for (let voice = 0; voice < Voices; voice++) {
            const pitch = live.pitches[voice]
            const string = live.strings[voice]
            if (pitch < 0 || string >= rows || live.levels[voice] < 1.0e-4) {continue}
            const along = Math.min(0.85, Math.max(0.0, BogenNames.stringPosition(open[string] ?? lowest, pitch)))
            const x = left + (bridge - left) * along
            graphics.beginPath()
            graphics.arc(x, yOf(rowOf(string)), 2.5 * devicePixelRatio, 0, Math.PI * 2)
            graphics.fill()
        }
    })
    const update = () => {
        name.textContent = BogenNames.Instruments.find(matches)?.name ?? "Custom"
        const open = openNotes()
        footer.textContent = open.map(note => MidiKeys.toFullString(note)).join(" ")
        display.update()
    }
    lifecycle.ownAll(
        ...[strings, body, material, finger, mode, sympathetic, position, pressure, ...notes].map(parameter => parameter.subscribe(update)),
        project.floats(0, values => {
            let changed = false
            for (let voice = 0; voice < Voices; voice++) {
                changed ||= Math.abs(values[voice] - live.levels[voice]) > 1.0e-4 || values[Voices + voice] !== live.pitches[voice]
                live.levels[voice] = values[voice]
                live.pitches[voice] = values[Voices + voice]
                live.strings[voice] = values[2 * Voices + voice]
            }
            if (changed) {display.update()}
        })
    )
    update()
    return (
        <div className={className}>
            <header>
                <div className="name">{chooser}</div>
                {display.element}
                {footer}
            </header>
        </div>
    )
}
