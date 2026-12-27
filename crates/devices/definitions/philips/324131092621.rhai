// Philips 324131092621 — Hue dimmer switch gen 1
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "324131092621").

import "local";

device(#{
    zigbee_model: ["RWL020", "RWL021"],
    model: "324131092621",
    vendor: "Philips",
    description: "Hue dimmer switch gen 1",
    white_label: [
        #{ vendor: "Philips", model: "324131137411" },
    ],
    ota: true,
    endpoints: #{ ep1: 1, ep2: 2 },

    exposes: [
        e::battery(),
        e::action(["on_press", "on_press_release", "on_hold", "on_hold_release", "up_press", "up_press_release", "up_hold", "up_hold_release", "down_press", "down_press_release", "down_hold", "down_hold_release", "off_press", "off_press_release", "off_hold", "off_hold_release"]),
        e::numeric("action_duration", access::STATE).with_unit("s").with_description("Triggered action duration in seconds").with_category("diagnostic"),
    ],

    from_zigbee: [
        local::fz_hue_dimmer_switch(),
        fz::battery(),
    ],

    extend: [
        local::philips_cluster(),
        quirk_checkin_interval("1_HOUR"),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::write("genBasic", 49, "bitmap16", 11, #{ manufacturer_code: 0x100b, endpoint: 2 }),
        zcl::bind("manuSpecificPhilips", #{ endpoint: 2 }),
        zcl::bind("genPowerCfg", #{ endpoint: 2 }),
        reporting::battery_percentage_remaining(#{ endpoint: 2 }),
    ],
});
