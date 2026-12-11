// Haozee HZ-WT02 — Water valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "HZ-WT02").
// In the Tuya folder for the converters of tuya.ts's fzLocal / tzLocal (devices/tuya/base).

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0049", manufacturer_name: "_TZ3000_kz1anoi8" },
    ],
    model: "HZ-WT02",
    vendor: "Haozee",
    description: "Water valve",

    exposes: [
        e::numeric("water_countdown", access::STATE_SET).with_unit("minute").with_description("Watering countdown to turn device off after a certain time").with_value_min(1).with_value_max(1440).with_value_step(1),
    ],

    from_zigbee: [local::fz_hz_wt02_countdown()],
    to_zigbee: [local::tz_hz_wt02_countdown()],

    extend: [
        battery(),
        on_off(#{ power_on_behavior: false }),
        custom_cluster("manuSpecificTuyaE001", 57345, #{  }, #{ commands: #{ "setCountdown": #{ id: 254, parameters: [#{ "name": "data", "type": 1008 }] } } }),
    ],
});
