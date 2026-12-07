// Tuya WSD500A — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "WSD500A").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_bguser20" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_yd2e749y" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_6uzkisv2" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_xr3htd96" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_fllyghyj" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_saiqcn0y" },
        #{ model_id: "TS0201", manufacturer_name: "_TZ3000_bjawzodf" },
    ],
    model: "WSD500A",
    vendor: "Tuya",
    description: "Temperature & humidity sensor",
    white_label: [
        #{ vendor: "Tuya", model: "TH02Z", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_fllyghyj" }, #{ manufacturer_name: "_TZ3000_saiqcn0y" }] },
    ],

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::battery_voltage(),
    ],

    from_zigbee: [local::fz_ts0201_battery(), fz::temperature(), fz::humidity()],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
