// Tuya IH-K009 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "IH-K009").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_dowj6gyi" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_8ybe88nf" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_akqdg6g7" },
        #{ manufacturer_name: "_TZ3000_zl1kmjqx" },
    ],
    model: "IH-K009",
    vendor: "Tuya",
    description: "Temperature & humidity sensor",
    white_label: [
        #{ vendor: "Tuya", model: "RSH-HS06_1", description: "Temperature & humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_zl1kmjqx" }] },
    ],

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery_voltage(),
    ],

    from_zigbee: [local::fz_ts0201_battery(), fz::temperature(), fz::humidity()],

    extend: [
        battery(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
