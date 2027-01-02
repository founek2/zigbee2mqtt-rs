// Develco SCAZB-141 — Smoke and carbon monoxide alarm with siren
// Not in zigbee-herdsman-converters 26.139.0. From ZHA's quirk zhaquirks/develco/smoke_alarm_us.py
// (zha-quirks 2.6.0), sold as frient's too: smoke is the IAS zone of endpoint 35 (with tamper and
// test), carbon monoxide the IAS zone of endpoint 46 (the device reports a zone type of its own,
// 0x0227), the battery (2.6 to 3.0 V) and the siren on endpoint 35, as frient's smoke alarm SMSZB-120
// (whose definition this follows). The quirk doesn't say whether it measures temperature, as the
// SMSZB-120 does: left out.

device(#{
    zigbee_model: ["SCAZB-141"],
    model: "SCAZB-141",
    vendor: "Develco",
    description: "Smoke and carbon monoxide alarm with siren",
    ota: true,
    endpoints: #{ "default": 35 },

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        battery(#{ voltage_to_percentage: #{ min: 2600, max: 3000 }, percentage: true, voltage: true, low_status: false, voltage_reporting: true, percentage_reporting: false }),
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "tamper", "battery_low", "test"], endpoint_id: 35 }),
        ias_zone_alarm(#{ zone_type: "carbon_monoxide", zone_attributes: ["alarm_1"], endpoint_id: 46 }),
        ias_warning(#{ reverse_payload: true, max_duration: #{ "min": 0, "max": 600 } }),
    ],

    configure: [
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 35 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 46 }),
        zcl::read("ssIasWd", ["maxDuration"], #{ endpoint: 35 }),
    ],
});
