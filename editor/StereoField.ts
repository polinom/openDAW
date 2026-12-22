import {AnimationFrame} from "@opendaw/lib-dom"
import type {PluginEditorContext} from "@opendaw/studio-adapters"
import {DefaultFactory} from "@opendaw/plugin-ui"

export const ScopePoints = 256

// the output's stereo field (mid up, side across) and the correlation of left and right below it
export const StereoField = (context: PluginEditorContext): HTMLCanvasElement => {
    const {lifecycle, project, theme} = context
    const factory = DefaultFactory.of(context)
    const values = new Float32Array(ScopePoints * 2 + 1)
    values[ScopePoints * 2] = 1.0
    const view = {peak: 0.0}
    const display = factory.canvas(({context: graphics, width, height, devicePixelRatio}) => {
        const barHeight = Math.round(6 * devicePixelRatio)
        const gap = Math.round(4 * devicePixelRatio)
        const size = Math.min(width, height - barHeight - gap)
        const centerX = width / 2
        const centerY = size / 2
        const radius = size / 2 - devicePixelRatio * 2
        graphics.lineWidth = devicePixelRatio
        graphics.strokeStyle = theme.grid(0.12)
        graphics.beginPath()
        graphics.moveTo(centerX, centerY - radius)
        graphics.lineTo(centerX, centerY + radius)
        graphics.moveTo(centerX - radius, centerY)
        graphics.lineTo(centerX + radius, centerY)
        const diagonal = radius * Math.SQRT1_2
        graphics.moveTo(centerX - diagonal, centerY - diagonal)
        graphics.lineTo(centerX + diagonal, centerY + diagonal)
        graphics.moveTo(centerX + diagonal, centerY - diagonal)
        graphics.lineTo(centerX - diagonal, centerY + diagonal)
        graphics.stroke()
        graphics.fillStyle = theme.grid(0.5)
        graphics.font = theme.font(8 * devicePixelRatio)
        graphics.textBaseline = "top"
        graphics.textAlign = "left"
        graphics.fillText("L", centerX - diagonal, centerY - diagonal)
        graphics.textAlign = "right"
        graphics.fillText("R", centerX + diagonal, centerY - diagonal)
        let peak = 0.0
        for (let index = 0; index < ScopePoints * 2; index++) {peak = Math.max(peak, Math.abs(values[index]))}
        view.peak = Math.max(peak, view.peak * 0.95)
        if (view.peak > 1.0e-4) {
            const scale = radius / (view.peak * Math.SQRT2)
            graphics.fillStyle = theme.display(0.6)
            const dot = Math.max(1, Math.round(1.5 * devicePixelRatio))
            for (let index = 0; index < ScopePoints; index++) {
                const left = values[index * 2]
                const right = values[index * 2 + 1]
                const x = centerX + (right - left) * scale
                const y = centerY - (left + right) * scale
                graphics.fillRect(x - dot / 2, y - dot / 2, dot, dot)
            }
        }
        const correlation = Math.max(-1.0, Math.min(1.0, values[ScopePoints * 2]))
        const barY = height - barHeight
        const barLeft = centerX - radius
        const barWidth = radius * 2
        graphics.fillStyle = theme.grid(0.12)
        graphics.fillRect(barLeft, barY, barWidth, barHeight)
        const markX = barLeft + (correlation + 1.0) * 0.5 * barWidth
        graphics.fillStyle = theme.color(correlation < 0.0 ? "red" : "green", 0.8)
        graphics.fillRect(Math.min(markX, centerX), barY, Math.abs(markX - centerX), barHeight)
        graphics.fillStyle = theme.grid(0.5)
        graphics.fillRect(centerX - devicePixelRatio / 2, barY, devicePixelRatio, barHeight)
    })
    lifecycle.ownAll(
        project.floats(0, floats => values.set(floats.subarray(0, values.length))),
        AnimationFrame.add(() => display.update())
    )
    return display.element
}
