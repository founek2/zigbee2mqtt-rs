// Niko 552-721X2 — Double connectable switch
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "552-721X2").

import "local";

device(#{
    zigbee_model: ["Double connectable switch,10A"],
    model: "552-721X2",
    vendor: "Niko",
    description: "Double connectable switch",
    ota: true,
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::action(["single_left", "hold_left", "release_left", "single_left_ext", "hold_left_ext", "release_left_ext", "single_right", "hold_right", "release_right", "single_right_ext", "hold_right_ext", "release_right_ext"]),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]),
        e::binary("action_reporting", access::ALL, true, false).with_description("Enable Action Reporting"),
        e::binary("led_enable", access::ALL, true, false).with_description("Enable LED"),
        e::enum_("led_color", access::ALL, ["ON", "OFF", "Blue", "Red", "Purple"]).with_description("LED ambient color"),
        e::binary("led_state", access::ALL, "ON", "OFF").with_description("LED state").with_endpoint("l1"),
        e::binary("led_state", access::ALL, "ON", "OFF").with_description("LED state").with_endpoint("l2"),
        e::enum_("led_sync_mode", access::ALL, ["Off", "On", "Inverted"]).with_description("Sync LED with relay state").with_endpoint("l1"),
        e::enum_("led_sync_mode", access::ALL, ["Off", "On", "Inverted"]).with_description("Sync LED with relay state").with_endpoint("l2"),
    ],

    from_zigbee: [
        fz::on_off(),
        local::fz_switch_operation_mode(),
        local::fz_switch_config(true),
    ],
    to_zigbee: [
        tz::on_off(),
        // meta.multiEndpointEnforce: the operation mode is written to endpoint 1
        local::tz_switch_operation_mode(1),
        local::tz_switch_action_reporting(),
        local::tz_led_enable(true),
        local::tz_led_color(),
        local::tz_switch_led_state(),
        local::tz_switch_led_sync_mode(),
    ],

    responders: [local::switch_action_responder(false)],

    extend: [
        custom_cluster("manuSpecificNikoConfig", 64512, #{ "switchOperationMode": #{ id: 0, type: 48, write: true, max: 255 }, "outletLedColor": #{ id: 256, type: 34, write: true, max: 16777215 }, "outletChildLock": #{ id: 257, type: 32, write: true, max: 255 }, "ledEnable": #{ id: 260, type: 32, write: true, max: 255 }, "ledState": #{ id: 261, type: 24, write: true, max: 3 }, "ledSyncMode": #{ id: 263, type: 27, write: true } }, #{ manufacturer_code: 4703 }),
        custom_cluster("manuSpecificNikoState", 64513, #{ "switchActionReporting": #{ id: 1, type: 24, write: true }, "switchAction": #{ id: 2, type: 27, write: true, max: 524287 } }, #{ manufacturer_code: 4703 }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::read("manuSpecificNikoConfig", ["switchOperationMode", "ledEnable", "ledState", "outletLedColor"], #{ endpoint: 1 }),
        zcl::write("manuSpecificNikoState", "switchActionReporting", "bitmap8", 17, #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoState", ["switchActionReporting"], #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoConfig", ["ledSyncMode"], #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoConfig", ["ledSyncMode"], #{ endpoint: 2 }),
        zcl::read("manuSpecificNikoConfig", ["ledState"], #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoConfig", ["ledState"], #{ endpoint: 2 }),
    ],
});
