// Slacky-DIY Watermeter_TLSR8258 — Water Meter
// Port of the zigbee-herdsman-converters definition (src/devices/slacky_diy.ts, "Watermeter_TLSR8258").

import "local";

device(#{
    zigbee_model: ["Watermeter_TLSR8258"],
    model: "Watermeter_TLSR8258",
    vendor: "Slacky-DIY",
    description: "Water Meter",
    ota: true,
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5]] }),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1"] }),
        battery(#{ voltage: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 21600, change: 0 }, voltage_reporting_config: #{ min: 3600, max: 21600, change: 0 } }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "4", lookup: [["on_off", 0], ["off_on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch 1" }),
        enum_lookup(#{ name: "switch_actions", endpoint_name: "5", lookup: [["on_off", 0], ["off_on", 1], ["toggle", 2]], cluster: "genOnOffSwitchCfg", attribute: "switchActions", description: "Actions switch 2" }),
        numeric(#{ name: "volume", endpoint_names: ["1"], access: "STATE_GET", cluster: "seMetering", attribute: "currentSummDelivered", reporting: #{ min: 0, max: 300, change: 0 }, unit: "L", description: "Hot water" }),
        numeric(#{ name: "volume", endpoint_names: ["2"], access: "STATE_GET", cluster: "seMetering", attribute: "currentSummDelivered", reporting: #{ min: 0, max: 300, change: 0 }, unit: "L", description: "Cold water" }),
        local::water_preset(),
    ],

    configure: [
        zcl::read("seMetering", [0xf000, 0xf001, 0xf002], #{ endpoint: 3 }),
    ],
});
