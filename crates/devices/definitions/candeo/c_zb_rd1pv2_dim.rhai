// Candeo C-ZB-RD1Pv2-DIM — Zigbee rotary dimmer pro (dimmer mode)
// Port of the zigbee-herdsman-converters definition (src/devices/candeo.ts, "C-ZB-RD1Pv2-DIM").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "C-ZB-RD1Pv2-DIM", manufacturer_name: "Candeo" },
    ],
    model: "C-ZB-RD1Pv2-DIM",
    vendor: "Candeo",
    description: "Zigbee rotary dimmer pro (dimmer mode)",

    extend: [
        light(#{ level_config: #{ features: ["on_level", "current_level_startup", "on_transition_time", "off_transition_time"] }, configure_reporting: true, level_reporting_config: #{ min: 1, max: 3600, change: 1 }, power_on_behavior: true, effect: false }),
        electricity_meter(#{ power: #{ min: 5, max: 300, change: 10 }, voltage: #{ min: 5, max: 600, change: 500 }, current: #{ min: 5, max: 900, change: 10 }, energy: #{ min: 5, max: 1800, change: 50 } }),
        local::release_command(),
    ],
    from_zigbee: [local::fz_rem_lite_ep2(), local::fz_knob_press()],
    to_zigbee: [local::tz_rem_lite_ep2()],
    exposes: [
        e::action(["double_pressed", "held", "released"]).with_endpoint("l2"),
        e::binary("rem_lite_ep2", access::ALL, "ON", "OFF")
            .with_label("Extra button commands")
            .with_description("When set to ON, extra button commands (double press, hold, release) functionality will be enabled. Please note: a 0.5s delay is added to a single knob press action when this setting is active.")
            .with_category("config"),
    ],
    configure: [
        // the device's endpoint 3 is removed from the database (herdsman `device.endpoints.splice`)
        zcl::remove_endpoint(3),
        zcl::read("genOnOff", [0x8000], #{ endpoint: 1 }),
    ] + local::bind_knob(),
});
