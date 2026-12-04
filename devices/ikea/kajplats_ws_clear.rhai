// IKEA KAJPLATS_WS_clear — KAJPLATS bulb, white spectrum, clear (Matter)
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "KAJPLATS_WS_clear").

device(#{
    zigbee_model: ["KAJPLATS E14 WS B38 CL 470lm", "KAJPLATS E27 WS G95 clear 806lm", "KAJPLATS E27 806lm 95mm smart WS", "KAJPLATS E27 WS G60 clear 470lm", "KAJPLATS E27 470lm smart WS", "KAJPLATS E12 WS B38 CL 450lm"],
    model: "KAJPLATS_WS_clear",
    vendor: "IKEA",
    description: "KAJPLATS bulb, white spectrum, clear (Matter)",
    white_label: [
        #{ vendor: "IKEA", model: "LED2402C3", description: "KAJPLATS E14 bulb, white spectrum, candle, clear, 470 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E14 WS B38 CL 470lm" }] },
        #{ vendor: "IKEA", model: "LED2401G5", description: "KAJPLATS E27 bulb, white spectrum, globe, clear, 806 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E27 WS G95 clear 806lm" }, #{ model_id: "KAJPLATS E27 806lm 95mm smart WS" }] },
        #{ vendor: "IKEA", model: "LED2411G3", description: "KAJPLATS E27 bulb, white spectrum, globe, clear, 470 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E27 WS G60 clear 470lm" }, #{ model_id: "KAJPLATS E27 470lm smart WS" }] },
        #{ vendor: "IKEA", model: "LED2402C3NA", description: "KAJPLATS E12 bulb, white spectrum, candle, clear, 450 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E12 WS B38 CL 450lm" }] },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, turns_off_at_brightness1: true, level_config: #{ features: ["on_off_transition_time", "execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
