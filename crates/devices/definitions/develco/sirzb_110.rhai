// Develco SIRZB-110 — Customizable siren
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "SIRZB-110").
import "local";

device(#{
    zigbee_model: ["SIRZB-110"],
    model: "SIRZB-110",
    vendor: "Develco",
    description: "Customizable siren",
    endpoints: #{ "default": 43 },

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        temperature(),
        battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "battery_low", "supervision_reports", "restore_reports", "test"], zone_status_reporting: true }),
        ias_warning(#{ reverse_payload: true, max_duration: #{ min: 0, max: 900 } }),
        local::squawk(),
    ],

    configure: [
        zcl::bind("ssIasZone", #{ endpoint: 43 }),
        zcl::bind("ssIasWd", #{ endpoint: 43 }),
        zcl::bind("genBasic", #{ endpoint: 43 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 43 }),
        zcl::read("ssIasWd", ["maxDuration"], #{ endpoint: 43 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
