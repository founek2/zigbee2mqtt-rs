// Gewiss GWA1231 — Chorus roller shutter module
// Port of the zigbee-herdsman-converters definition (src/devices/gewiss.ts, "GWA1231").

device(#{
    zigbee_model: ["GWA1531_Shutter", "GWA1231_SHUTTER"],
    model: "GWA1231",
    vendor: "Gewiss",
    description: "Chorus roller shutter module",
    white_label: [
        #{ vendor: "Gewiss", model: "GWA1531", fingerprint: [#{ model_id: "GWA1531_Shutter" }] },
    ],

    extend: [
        window_covering(#{ controls: ["lift"], cover_inverted: true, configure_reporting: false }),
        custom_cluster("gewissLed", 64889, #{ "ledStandby": #{ id: 1, type: 32 }, "ledMovimento": #{ id: 3, type: 32 } }, #{ manufacturer_code: 6548 }),
        // gewissShutterConfigure(): a device that rejects the reporting is left as it is
        extend(#{ configure: [zcl::attempt([
            zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
            zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 600, 1, #{ endpoint: 1 }),
        ])] }),
        numeric(#{ name: "opening_time", cluster: "closuresWindowCovering", attribute: #{ id: 257, type: 33 }, description: "Opening/ascent time in seconds", value_min: 0, value_max: 300, value_step: 1, unit: "s", access: "ALL", manufacturer_code: 6548 }),
        numeric(#{ name: "closing_time", cluster: "closuresWindowCovering", attribute: #{ id: 258, type: 33 }, description: "Closing/descent time in seconds", value_min: 0, value_max: 300, value_step: 1, unit: "s", access: "ALL", manufacturer_code: 6548 }),
        numeric(#{ name: "led_standby_brightness", cluster: "gewissLed", attribute: #{ id: 1, type: 32 }, description: "LED standby brightness", value_min: 0, value_max: 100, value_step: 1, unit: "%", scale: 2.55, access: "ALL", manufacturer_code: 6548 }),
        numeric(#{ name: "led_moving_brightness", cluster: "gewissLed", attribute: #{ id: 3, type: 32 }, description: "LED brightness while moving", value_min: 0, value_max: 100, value_step: 1, unit: "%", scale: 2.55, access: "ALL", manufacturer_code: 6548 }),
    ],
});
