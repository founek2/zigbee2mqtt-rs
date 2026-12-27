// Niko 552-721X1 — Single connectable switch
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "552-721X1").

import "local";

device(#{
    zigbee_model: ["Single connectable switch,10A"],
    model: "552-721X1",
    vendor: "Niko",
    description: "Single connectable switch",
    ota: true,

    exposes: [
        e::switch_(),
        e::action(["single", "hold", "release", "single_ext", "hold_ext", "release_ext"]),
        e::enum_("operation_mode", access::ALL, ["control_relay", "decoupled"]),
        e::binary("action_reporting", access::ALL, true, false).with_description("Enable Action Reporting"),
        e::binary("led_enable", access::ALL, true, false).with_description("Enable LED"),
        e::enum_("led_color", access::ALL, ["ON", "OFF", "Blue", "Red", "Purple"]).with_description("LED ambient color"),
        e::binary("led_state", access::ALL, "ON", "OFF").with_description("LED state"),
        e::enum_("led_sync_mode", access::ALL, ["Off", "On", "Inverted"]).with_description("Sync LED with relay state"),
    ],

    from_zigbee: [
        fz::on_off(),
        local::fz_switch_operation_mode(),
        local::fz_switch_config(false),
    ],
    to_zigbee: [
        tz::on_off(),
        local::tz_switch_operation_mode(()),
        local::tz_switch_action_reporting(),
        local::tz_led_enable(true),
        local::tz_led_color(),
        local::tz_switch_led_state(),
        local::tz_switch_led_sync_mode(),
    ],

    responders: [local::switch_action_responder(true)],

    extend: [
        custom_cluster("manuSpecificNikoConfig", 64512, #{ "switchOperationMode": #{ id: 0, type: 48, write: true, max: 255 }, "outletLedColor": #{ id: 256, type: 34, write: true, max: 16777215 }, "outletChildLock": #{ id: 257, type: 32, write: true, max: 255 }, "ledEnable": #{ id: 260, type: 32, write: true, max: 255 }, "ledState": #{ id: 261, type: 24, write: true, max: 3 }, "ledSyncMode": #{ id: 263, type: 27, write: true } }, #{ manufacturer_code: 4703 }),
        custom_cluster("manuSpecificNikoState", 64513, #{ "switchActionReporting": #{ id: 1, type: 24, write: true }, "switchAction": #{ id: 2, type: 27, write: true, max: 524287 } }, #{ manufacturer_code: 4703 }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoConfig", ["switchOperationMode", "ledEnable", "ledState", "outletLedColor"], #{ endpoint: 1 }),
        zcl::write("manuSpecificNikoState", "switchActionReporting", "bitmap8", 1, #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoState", ["switchActionReporting"], #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoConfig", ["ledSyncMode"], #{ endpoint: 1 }),
        zcl::read("manuSpecificNikoConfig", ["ledState"], #{ endpoint: 1 }),
    ],
});
