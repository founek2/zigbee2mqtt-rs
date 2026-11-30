// Slacky-DIY Smoke Sensor TLSR8258 — Smoke Sensor on Rubezh IP 212-50M2 base
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "Smoke Sensor TLSR8258").

device(#{
    zigbee_model: ["Smoke_Sensor_TLSR8258"],
    model: "Smoke Sensor TLSR8258",
    vendor: "Slacky-DIY",
    description: "Smoke Sensor on Rubezh IP 212-50M2 base",
    ota: true,

    extend: [
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(#{ voltage: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 0 }, voltage_reporting_config: #{ min: 3600, max: 21600, change: 0 } }),
        commands_on_off(),
        enum_lookup(#{ access: "STATE", name: "switch_type", lookup: [["toggle", 0]], cluster: "genOnOffSwitchCfg", attribute: "switchType", description: "Type switch" }),
        enum_lookup(#{ name: "switch_actions", lookup: [["on_off", 0], ["off_on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
    ],
});
