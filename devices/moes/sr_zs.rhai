// Moes SR-ZS — Smart switch (light + sence)
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "SR-ZS").

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_vaq2bfcu" },
    ],
    model: "SR-ZS",
    vendor: "Moes",
    description: "Smart switch (light + sence)",

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        tuya::on_off(#{ endpoints: ["l1", "l2", "l3"], power_on_behavior2: true, switch_mode: true }),
        action_enum_lookup(#{ cluster: "genOnOff", commands: ["commandTuyaAction"], attribute: "value", action_lookup: [["button", 0]], button_lookup: [["1_up", 4], ["1_down", 1], ["2_up", 5], ["2_down", 2], ["3_up", 6], ["3_down", 3]] }),
        tuya::led_indicator(),
    ],
});
