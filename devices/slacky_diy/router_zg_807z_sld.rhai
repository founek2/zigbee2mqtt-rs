// Slacky-DIY Router-ZG-807Z-SlD — Tuya router with custom firmware
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "Router-ZG-807Z-SlD").

device(#{
    zigbee_model: ["Router-ZG-807Z-SlD"],
    model: "Router-ZG-807Z-SlD",
    vendor: "Slacky-DIY",
    description: "Tuya router with custom firmware",
    ota: true,

    extend: [
        custom_cluster("SlackyDiyCustomCluster", 65381, #{ "txPower": #{ id: 0, type: 48, manufacturer_code: 25957 } }, #{ manufacturer_code: 25957 }),
        battery(#{ voltage: true, voltage_reporting: true, low_status: true, percentage_reporting_config: #{ min: 5, max: 3600, change: 0 }, voltage_reporting_config: #{ min: 5, max: 3600, change: 0 }, low_status_reporting_config: #{ min: 0, max: 3600, change: 0 } }),
        numeric(#{ name: "uptime_time", access: "STATE_GET", cluster: "genTime", attribute: "time", reporting: #{ min: 60, max: 3600, change: 15 }, unit: "sec", description: "Uptime of device" }),
        enum_lookup(#{ name: "tx_power", cluster: "SlackyDiyCustomCluster", attribute: "txPower", lookup: [["0 dBm", 0], ["5 dBm", 1], ["10 dBm", 2]], reporting: false, description: "Rf power config" }),
        enum_lookup(#{ name: "switch_actions", lookup: [["on_off", 0], ["off_on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch" }),
    ],
});
