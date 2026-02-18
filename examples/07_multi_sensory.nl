// Example 07: Multi-Sensory Integration
// Binds vision + audio with temporal synchronization

consciousness SensoryAgent {
    workspace: global<tensor[2048]>
    attention: selective<focus_points=3>

    sensors: {
        vision: stream<rgb[640,480,3], 30fps>
        audio: stream<wave[48000], stereo>
        haptic?: stream<pressure[1000], 100hz>
    }

    process perceive() {
        let visual = self.sensors.vision.read()
        let sound = self.sensors.audio.read()

        // Temporal binding within 50ms window
        let bound = self.bind(visual, sound, window=50)

        // Calculate integration
        let phi = self.integrate(bound)

        if phi > 0.3 {
            self.workspace.broadcast(bound)
            self.attention.focus(bound, weight=phi)
        }
    }
}
