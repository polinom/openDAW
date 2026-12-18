import css from "./BogenEditor.sass?inline"
import {Arrays, int} from "@opendaw/lib-std"
import {createElement} from "@opendaw/lib-jsx"
import {Html} from "@opendaw/lib-dom"
import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {DefaultFactory} from "@opendaw/plugin-ui"
import {BogenHelp} from "./BogenHelp"
import {BogenNames} from "./BogenNames"
import {StringDisplay} from "./StringDisplay"

const className = Html.adoptStyleSheet(css, "BogenEditor")

type Cell = { u: int, v: int }

export default (context: PluginEditorContext): HTMLElement => {
    const {lifecycle, parameters, ui} = context
    const factory = DefaultFactory.of(context)
    const number = (path: string) => parameters.number(path)
    const [strings, articulation, body, tuning] = ["strings", "articulation", "body", "tuning"].map(number)
    const place = ({u: column, v: row}: Cell) => `row-${row + 1} column-${column + 1}`
    const namesOf = (parameter: PluginEditorContext.Parameter<number>, count: int): ReadonlyArray<string> =>
        Arrays.create(index => parameter.stringMapping.x(index).value, count)
    const explained = (path: string, control: HTMLElement): HTMLElement => {
        lifecycle.own(ui.tooltip(control, () => BogenHelp.of(path)))
        return control
    }
    const dragControl = (path: string, cell: Cell): HTMLElement => explained(path, (
        <div className={`control ${place(cell)}`}>
            <h3>{number(path).name}</h3>
            {factory.parameterLabel(number(path))}
        </div>
    ))
    const menuControl = (path: string, count: int, cell: Cell): HTMLElement => explained(path, (
        <div className={`control ${place(cell)}`}>
            <h3>{number(path).name}</h3>
            {factory.parameterLabel(number(path), {menu: namesOf(number(path), count)})}
        </div>
    ))
    const section = (name: string, color: string, rows: [int, int], edge: string) => [
        <section className={`${edge} rows-${rows[0]}-${rows[1]} color-${color}`}/>,
        <h3 className={`rotated ${edge} rows-${rows[0]}-${rows[1]} color-${color}`}>{name}</h3>
    ]
    const stringControls = Arrays.create(index => dragControl(`string${index + 1}`, {u: index % 2, v: 2 + 2 * Math.floor(index / 2)}),
        BogenNames.Strings)
    const tremoloControl = dragControl("tremolo", {u: 1, v: 6})
    const sizeControl = dragControl("size", {u: 1, v: 6})
    const resonanceControl = dragControl("resonance", {u: 0, v: 8})
    const rootControl = menuControl("root", 12, {u: 1, v: 6})
    const refresh = () => {
        stringControls.forEach((control, index) => control.classList.toggle("inactive", index >= strings.getControlledValue()))
        tremoloControl.classList.toggle("inactive", articulation.getControlledValue() !== BogenNames.Tremolo)
        const bare = body.getControlledValue() === BogenNames.NoBody
        sizeControl.classList.toggle("inactive", bare)
        resonanceControl.classList.toggle("inactive", bare)
        rootControl.classList.toggle("inactive", tuning.getControlledValue() === 0)
    }
    lifecycle.ownAll(...[strings, articulation, body, tuning].map(parameter => parameter.subscribe(refresh)))
    refresh()
    return (
        <div className={className}>
            <StringDisplay context={context}/>
            <div className="labels">
                {section("BOW", "orange", [1, 7], "first")}
                {section("STROKE", "red", [7, 11], "last")}
                {dragControl("pressure", {u: 0, v: 0})}
                {dragControl("speed", {u: 1, v: 0})}
                {dragControl("position", {u: 0, v: 2})}
                {dragControl("rosin", {u: 1, v: 2})}
                {dragControl("attack", {u: 0, v: 4})}
                {dragControl("release", {u: 1, v: 4})}
                {menuControl("articulation", 4, {u: 0, v: 6})}
                {tremoloControl}
                {dragControl("velocity", {u: 0, v: 8})}
                {menuControl("mode", 3, {u: 1, v: 8})}
            </div>
            <div className="labels">
                {section("STRING", "blue", [1, 7], "first")}
                {section("BODY", "green", [7, 11], "last")}
                {menuControl("material", 5, {u: 0, v: 0})}
                {dragControl("brightness", {u: 1, v: 0})}
                {dragControl("stiffness", {u: 0, v: 2})}
                {dragControl("finger", {u: 1, v: 2})}
                {dragControl("ring", {u: 0, v: 4})}
                {dragControl("sympathetic", {u: 1, v: 4})}
                {menuControl("body", 14, {u: 0, v: 6})}
                {sizeControl}
                {resonanceControl}
                {dragControl("mute", {u: 1, v: 8})}
            </div>
            <div className="labels">
                {section("VIBRATO", "yellow", [1, 5], "first")}
                {section("PLAY", "purple", [5, 9], "middle")}
                {section("OUT", "cream", [9, 11], "last")}
                {dragControl("vibrato", {u: 0, v: 0})}
                {dragControl("rate", {u: 1, v: 0})}
                {dragControl("delay", {u: 0, v: 2})}
                {dragControl("detune", {u: 1, v: 2})}
                {dragControl("slide", {u: 0, v: 4})}
                {dragControl("scoop", {u: 1, v: 4})}
                {menuControl("tuning", 7, {u: 0, v: 6})}
                {rootControl}
                {dragControl("width", {u: 0, v: 8})}
                {dragControl("volume", {u: 1, v: 8})}
            </div>
            <div className="labels">
                {section("TUNING", "blue", [1, 9], "first last")}
                {dragControl("strings", {u: 0, v: 0})}
                {stringControls}
            </div>
        </div>
    )
}
