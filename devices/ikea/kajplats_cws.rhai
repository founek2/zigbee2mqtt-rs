// IKEA KAJPLATS_CWS — KAJPLATS bulb, color/white spectrum (Matter)
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "KAJPLATS_CWS").

device(#{
    zigbee_model: ["KAJPLATS E27 CWS globe 1055lm", "KAJPLATS E14 CWS globe 806lm", "KAJPLATS GU10 CWS 575lm", "KAJPLATS E26 CWS globe 1100lm", "KAJPLATS E12 CWS globe 800lm"],
    fingerprint: [
        #{ model_id: "", manufacturer_name: "", hardware_version: 1, date_code: "", sw_build_id: "", zcl_version: 8, app_version: 0, endpoints: [#{ id: 1, profile_id: 260, device_id: 269, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096], output_clusters: [] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }] },
    ],
    model: "KAJPLATS_CWS",
    vendor: "IKEA",
    description: "KAJPLATS bulb, color/white spectrum (Matter)",
    white_label: [
        #{ vendor: "IKEA", model: "LED2405G8", description: "KAJPLATS E27 bulb, color/white spectrum, globe, opal, 1055 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E27 CWS globe 1055lm" }] },
        #{ vendor: "IKEA", model: "LED2409G6", description: "KAJPLATS E14 bulb, color/white spectrum, globe, opal, 806 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E14 CWS globe 806lm" }] },
        #{ vendor: "IKEA", model: "LED2410R5/LED2410R5NA", description: "KAJPLATS GU10 bulb, color/white spectrum, 470/575 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS GU10 CWS 575lm" }] },
        #{ vendor: "IKEA", model: "LED2405G8NA", description: "KAJPLATS E26 bulb, color/white spectrum, globe, opal, 1100 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E26 CWS globe 1100lm" }] },
        #{ vendor: "IKEA", model: "LED2409G6NA", description: "KAJPLATS E12 bulb, color/white spectrum, globe, opal, 800 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E12 CWS globe 800lm" }] },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 555] }, color: #{ modes: ["xy", "hs"], apply_red_fix: false, enhanced_hue: false }, turns_off_at_brightness1: true, level_config: #{ features: ["on_off_transition_time", "execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
