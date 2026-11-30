// Slacky-DIY ZG-222ZA-z-SlD — Tuya water leak sensor with custom firmware
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "ZG-222ZA-z-SlD").

device(#{
    zigbee_model: ["ZG-222ZA-z-SlD", "ZG-222Z-z-SlD", "SNZB-05-z-SlD"],
    model: "ZG-222ZA-z-SlD",
    vendor: "Slacky-DIY",
    description: "Tuya water leak sensor with custom firmware",
    ota: true,

    extend: [
        battery(#{ voltage: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 0 }, voltage_reporting_config: #{ min: 3600, max: 21600, change: 0 } }),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
        commands_on_off(),
        enum_lookup(#{ name: "switch_actions", lookup: [["off", 0], ["on", 1]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
    ],
});
