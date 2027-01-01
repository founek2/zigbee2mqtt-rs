// Develco SMSZB-120 — Smoke detector with siren
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "SMSZB-120").

device(#{
    zigbee_model: ["SMSZB-120", "GWA1512_SmokeSensor"],
    model: "SMSZB-120",
    vendor: "Develco",
    description: "Smoke detector with siren",
    version: "0.0.1",
    white_label: [
        #{ vendor: "Frient", model: "94430", description: "Smart Intelligent Smoke Alarm" },
        #{ vendor: "Cavius", model: "2103", description: "RF SMOKE ALARM, 5 YEAR 65MM" },
    ],
    ota: true,
    endpoints: #{ "default": 35 },

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        develco::fault_status(),
        temperature(),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "battery_low", "supervision_reports", "restore_reports", "test"] }),
        ias_warning(#{ reverse_payload: true, max_duration: #{ "min": 0, "max": 600 } }),
    ],

    configure: [
        zcl::bind("genBinaryInput", #{ endpoint: 35 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 35 }),
        zcl::read("genBinaryInput", ["reliability", "statusFlags"], #{ endpoint: 35 }),
        zcl::read("ssIasWd", ["maxDuration"], #{ endpoint: 35 }),
    ],
});
