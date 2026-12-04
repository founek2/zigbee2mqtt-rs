// Müller Licht 404031 — Tint Armaro
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404031").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_id: 4635, manufacturer_name: "MLI", model_id: "CCT Lighting", power_source: "Mains (single phase)", endpoints: [#{ id: 1, profile_id: 49246, device_id: 544, input_clusters: [0, 3, 4, 5, 6, 8, 768, 2821, 4096], output_clusters: [25] }, #{ id: 242, profile_id: 41440, device_id: 102, input_clusters: [33], output_clusters: [33] }] },
    ],
    model: "404031",
    vendor: "Müller Licht",
    description: "Tint Armaro",

    extend: [
        muller_licht_light(#{ color_temp: #{  } }),
    ],
});
