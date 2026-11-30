// Woox R9077 — RGB+CCT LED
// Port of the zigbee-herdsman-converters definition (src/devices/woox.ts, "R9077").

device(#{
    fingerprint: [
        #{ model_id: "TS0505A", manufacturer_name: "_TZ3000_keabpigv" },
    ],
    model: "R9077",
    vendor: "Woox",
    description: "RGB+CCT LED",

    extend: [
        tuya::light(#{ color_temp: #{  }, color: #{ apply_red_fix: true }, do_not_disturb: false, color_power_on_behavior: false }),
    ],
});
