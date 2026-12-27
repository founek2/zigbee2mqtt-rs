// Philips 929002398602 — Hue dimmer switch gen 2
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "929002398602").
// The buttons arrive as `hueNotification` of herdsman-converters' `manuSpecificPhilips` cluster
// (philips.m.addManuSpecificPhilipsCluster), decoded by philips.fz.hue_dimmer_switch. The
// fz.ignore_command_* converters only skip herdsman's "no converter" log and are left out.

import "local";

device(#{
    zigbee_model: ["RWL022"],
    model: "929002398602",
    vendor: "Philips",
    description: "Hue dimmer switch gen 2",
    ota: true,

    extend: [
        local::philips_cluster(),
    ],

    from_zigbee: [local::fz_hue_dimmer_switch(), fz::battery(), fz::command_recall()],

    exposes: [
        e::battery(),
        e::action([
            "on_press", "on_hold", "on_press_release", "on_hold_release",
            "off_press", "off_hold", "off_press_release", "off_hold_release",
            "up_press", "up_hold", "up_press_release", "up_hold_release",
            "down_press", "down_hold", "down_press_release", "down_hold_release",
            "recall_0", "recall_1",
        ]),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("manuSpecificPhilips", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::write("genBasic", 0x0031, "bitmap16", 0x000b,
            #{ manufacturer_code: 0x100b, disable_default_response: true, endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
