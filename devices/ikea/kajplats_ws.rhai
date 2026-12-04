// IKEA KAJPLATS_WS — KAJPLATS bulb, white spectrum (Matter)
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "KAJPLATS_WS").

device(#{
    zigbee_model: ["KAJPLATS E27 WS globe 470lm", "KAJPLATS E27 WS globe 1055lm", "KAJPLATS GU10 WS 575lm", "KAJPLATS E27 WS globe 1521lm", "KAJPLATS E14 WS globe 806lm", "KAJPLATS E26 WS globe 450lm", "KAJPLATS E26 WS globe 1100lm", "KAJPLATS E26 WS globe 1600lm", "KAJPLATS E12 WS globe 800lm"],
    fingerprint: [
        #{ model_id: "", manufacturer_name: "", hardware_version: 1, date_code: "", zcl_version: 8, app_version: 0, endpoints: [#{ id: 1, profile_id: 260, device_id: 268, input_clusters: [0, 3, 4, 5, 6, 8, 768, 4096], output_clusters: [] }, #{ id: 242, profile_id: 41440, device_id: 97, input_clusters: [], output_clusters: [33] }] },
    ],
    model: "KAJPLATS_WS",
    vendor: "IKEA",
    description: "KAJPLATS bulb, white spectrum (Matter)",
    white_label: [
        #{ vendor: "IKEA", model: "LED2406G4", description: "KAJPLATS E27 bulb, white spectrum, globe, opal, 470 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E27 WS globe 470lm" }] },
        #{ vendor: "IKEA", model: "LED2407G8", description: "KAJPLATS E27 bulb, white spectrum, globe, opal, 1055 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E27 WS globe 1055lm" }] },
        #{ vendor: "IKEA", model: "LED2403R5/LED2403R5NA", description: "KAJPLATS GU10 bulb, white spectrum, 575 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS GU10 WS 575lm" }] },
        #{ vendor: "IKEA", model: "LED2408G10", description: "KAJPLATS E27 bulb, white spectrum, globe, opal, 1521 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E27 WS globe 1521lm" }] },
        #{ vendor: "IKEA", model: "LED2404G6", description: "KAJPLATS E14 bulb, white spectrum, globe, opal, 806 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E14 WS globe 806lm" }] },
        #{ vendor: "IKEA", model: "LED2406G4NA", description: "KAJPLATS E26 bulb, white spectrum, globe, opal, 450 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E26 WS globe 450lm" }] },
        #{ vendor: "IKEA", model: "LED2407G8NA", description: "KAJPLATS E26 bulb, white spectrum, globe, opal, 1100 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E26 WS globe 1100lm" }] },
        #{ vendor: "IKEA", model: "LED2408G10NA", description: "KAJPLATS E26 bulb, white spectrum, globe, opal, 1600 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E26 WS globe 1600lm" }] },
        #{ vendor: "IKEA", model: "LED2404G6NA", description: "KAJPLATS E12 bulb, white spectrum, globe, opal, 800 lm (Matter)", fingerprint: [#{ model_id: "KAJPLATS E12 WS globe 800lm" }] },
    ],

    extend: [
        light(#{ color_temp: #{ range: [153, 454] }, turns_off_at_brightness1: true, level_config: #{ features: ["on_off_transition_time", "execute_if_off", "current_level_startup"] } }),
        identify(),
    ],
});
