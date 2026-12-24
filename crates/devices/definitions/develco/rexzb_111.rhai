// Develco REXZB-111 — Range extender with backup battery
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "REXZB-111").

import "local";

device(#{
    zigbee_model: ["REXZB-111"],
    model: "REXZB-111",
    vendor: "Develco",
    description: "Range extender with backup battery",
    white_label: [
        #{ vendor: "Frient", model: "REXZB-111" },
    ],
    ota: true,
    endpoints: #{ "default": 37 },

    extend: [
        develco::gen_basic_cluster(),
        develco::ias_zone_cluster(),
        develco::read_gen_basic_primary_versions(),
        battery(#{ voltage: true, voltage_reporting: true, voltage_reporting_config: #{ min: "1_HOUR", max: "MAX", change: 10 }, voltage_to_percentage: #{ min: 3450, max: 4100 }, percentage: true, percentage_reporting: false, low_status: false }),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["battery_low", "battery_defect"] }),
        local::ac_connected(),
        local::led_indications(),
        local::tx_power(),
        local::zone_status_interval(),
        identify(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 37 }),
        zcl::bind("ssIasZone", #{ endpoint: 37 }),
        zcl::bind("genBasic", #{ endpoint: 37 }),
        zcl::bind("genIdentify", #{ endpoint: 37 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 10, #{ endpoint: 37 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 37 }),
        zcl::optional(zcl::read("ssIasZone", ["zoneStatus"], #{ endpoint: 37 })),
    ],
});
