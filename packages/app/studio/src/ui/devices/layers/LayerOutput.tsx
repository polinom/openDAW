import css from "./LayerOutput.sass?inline"
import {Lifecycle} from "@opendaw/lib-std"
import {createElement} from "@opendaw/lib-jsx"
import {Events, Html} from "@opendaw/lib-dom"
import {gainToDb} from "@opendaw/lib-dsp"
import {CompositeCell} from "@opendaw/studio-adapters"
import {VolumeSlider} from "@opendaw/plugin-ui"
import {StudioService} from "@/service/StudioService"
import {AutomationControl} from "@/ui/components/AutomationControl"
import {PeakMeter} from "@/ui/components/PeakMeter"
import {TextTooltip} from "@/ui/surface/TextTooltip"

const className = Html.adoptStyleSheet(css, "LayerOutput")

type Construct = {
    lifecycle: Lifecycle
    service: StudioService
    cell: CompositeCell
}

export const LayerOutput = ({lifecycle, service, cell}: Construct) => {
    const {project: {editing, midiLearning, liveStreamReceiver}} = service
    const {gain} = cell.namedParameter
    const peaks = new Float32Array(2).fill(Number.NEGATIVE_INFINITY)
    const highest = {value: Number.NEGATIVE_INFINITY}
    const gainLabel: HTMLElement = <div className="value-display"/>
    const peakLabel: HTMLElement = <div className="value-display peak"/>
    const updateGainLabel = () => gainLabel.textContent = gain.stringMapping.x(gain.getControlledValue()).value
    const updatePeakLabel = () => {
        peakLabel.textContent = highest.value > -96 ? highest.value.toFixed(1) : "-∞"
        peakLabel.classList.toggle("clipping", highest.value > 0.0)
    }
    updateGainLabel()
    updatePeakLabel()
    lifecycle.ownAll(
        gain.subscribe(updateGainLabel),
        liveStreamReceiver.subscribeFloats(cell.address, values => {
            peaks[0] = gainToDb(values[0])
            peaks[1] = gainToDb(values[1])
            const peak = Math.max(peaks[0], peaks[1])
            if (peak <= highest.value) {return}
            highest.value = peak
            updatePeakLabel()
        }),
        service.subscribeSignal(() => {
            highest.value = Number.NEGATIVE_INFINITY
            updatePeakLabel()
        }, "reset-peaks"),
        Events.subscribe(peakLabel, "pointerdown", event => {
            service.resetPeaks()
            event.stopPropagation()
            event.preventDefault()
        }),
        TextTooltip.default(peakLabel, () => "Click to reset")
    )
    return (
        <div className={className}>
            {gainLabel}
            {peakLabel}
            <AutomationControl lifecycle={lifecycle} editing={editing} midiLearning={midiLearning}
                               tracks={cell.audioUnitBoxAdapter().tracks} parameter={gain}>
                <VolumeSlider lifecycle={lifecycle} editing={editing} parameter={gain}/>
            </AutomationControl>
            <PeakMeter lifecycle={lifecycle} peaks={peaks}/>
        </div>
    )
}
