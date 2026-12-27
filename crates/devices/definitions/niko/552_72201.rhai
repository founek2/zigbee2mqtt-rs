// Niko 552-72201 — Connectable dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "552-72201").

import "local";

device(#{
    zigbee_model: ["Connectable dimmer,3-200W,2-wire"],
    model: "552-72201",
    vendor: "Niko",
    description: "Connectable dimmer",
    ota: true,

    exposes: [
        e::light().with_brightness().with_level_config(),
        e::binary("led_enable", access::ALL, true, false).with_description("Enable LED"),
        e::enum_("led_color", access::ALL, ["ON", "OFF", "Blue", "Red", "Purple"]).with_description("LED ambient color"),
    ],

    from_zigbee: [fz::on_off(), fz::brightness(), fz::level_config(), fz::command_move(), fz::command_stop(), local::fz_switch_config(false)],
    to_zigbee: [tz::light_onoff_brightness(), tz::level_config(), local::tz_led_enable(true), local::tz_led_color()],

    extend: [
        custom_cluster("manuSpecificNikoConfig", 64512, #{ "switchOperationMode": #{ id: 0, type: 48, write: true, max: 255 }, "outletLedColor": #{ id: 256, type: 34, write: true, max: 16777215 }, "outletChildLock": #{ id: 257, type: 32, write: true, max: 255 }, "ledEnable": #{ id: 260, type: 32, write: true, max: 255 }, "ledState": #{ id: 261, type: 24, write: true, max: 3 }, "ledSyncMode": #{ id: 263, type: 27, write: true } }, #{ manufacturer_code: 4703 }),
        custom_cluster("manuSpecificNikoState", 64513, #{ "switchActionReporting": #{ id: 1, type: 24, write: true }, "switchAction": #{ id: 2, type: 27, write: true, max: 524287 } }, #{ manufacturer_code: 4703 }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::brightness(#{ endpoint: 1 }),
        zcl::read("manuSpecificNikoConfig", ["ledEnable", "outletLedColor"], #{ endpoint: 1 }),
    ],
});
