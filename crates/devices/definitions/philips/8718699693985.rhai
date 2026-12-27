// Philips 8718699693985 — Hue smart button
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8718699693985").

import "local";

// philips.fz.hue_smart_button_event: always of the one button
fn fz_hue_smart_button_event() {
    #{ cluster: "manuSpecificPhilips", types: ["commandHueNotification"],
       convert: |msg, meta| switch msg.data.type {
           0 => #{ action: "press" }, 1 => #{ action: "hold" }, 2 | 3 => #{ action: "release" }, _ => #{},
       } }
}

device(#{
    zigbee_model: ["ROM001", "RDM003"],
    model: "8718699693985",
    vendor: "Philips",
    description: "Hue smart button",
    ota: true,

    exposes: [
        e::battery(),
        e::action(["on", "off", "press", "hold", "release"]),
    ],

    from_zigbee: [
        fz::command_on(),
        fz::command_off_with_effect(),
        fz::command_step(),
        fz_hue_smart_button_event(),
        fz::battery(),
    ],

    extend: [
        local::philips_cluster(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::write("genBasic", 49, "bitmap16", 11, #{ manufacturer_code: 0x100b, endpoint: 1 }),
        zcl::bind("manuSpecificPhilips", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
