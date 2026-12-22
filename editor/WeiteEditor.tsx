import css from "./WeiteEditor.sass?inline"
import {ValueGuide, ValueMapping} from "@opendaw/lib-std"
import {createElement} from "@opendaw/lib-jsx"
import {Html} from "@opendaw/lib-dom"
import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {DefaultFactory} from "@opendaw/plugin-ui"
import {StereoField} from "./StereoField"

const className = Html.adoptStyleSheet(css, "WeiteEditor")

const FullStereo: ValueGuide.Options = {snap: {threshold: 0.5, snapLength: 12}}
const BypassMapping = ValueMapping.exponential(20.0, 20_000.0)
const CommonBypass: ValueGuide.Options = {snap: {threshold: [100, 200, 400].map(hz => BypassMapping.x(hz)), snapLength: 12}}

export default (context: PluginEditorContext): HTMLElement => {
    const {parameters} = context
    const factory = DefaultFactory.of(context)
    return (
        <div className={className}>
            <div className="field">{StereoField(context)}</div>
            {factory.knob(parameters.number("width"), {guide: FullStereo, color: "blue"})}
            {factory.knob(parameters.number("lowBypass"), {guide: CommonBypass})}
            <div className="mono">
                {factory.checkbox(parameters.boolean("mono"), "Mono", {color: "cream", activeColor: "orange", tooltip: "Play the mono sum"})}
            </div>
        </div>
    )
}
