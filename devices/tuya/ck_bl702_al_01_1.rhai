// eWeLink CK-BL702-AL-01_1 — Zigbee 3.0 15W led light bulb E27 RGBCW
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CK-BL702-AL-01_1").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_bfwvfyx1" },
    ],
    model: "CK-BL702-AL-01_1",
    vendor: "eWeLink",
    description: "Zigbee 3.0 15W led light bulb E27 RGBCW",

    exposes: [
        e::binary("do_not_disturb", access::STATE_SET, true, false).with_description("Controls state after power outage: false = on, true = restore previous state").with_category("config"),
    ],
    to_zigbee: [tuya::tz_do_not_disturb()],

    extend: [
        light(#{ color_temp: #{ range: [25, 1000], startup: true }, effect: true, power_on_behavior: true, move_to_level_with_on_off_disable: true, color: #{ modes: ["hs", "xy"], enhanced_hue: false } }),
    ],

    configure: [
        zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 29 }, #{ endpoint: 1 }),
    ],
});
