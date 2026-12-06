// Develco MOSZB-141 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "MOSZB-141").

device(#{
    zigbee_model: ["MOSZB-141"],
    model: "MOSZB-141",
    vendor: "Develco",
    description: "Motion sensor",

    extend: [
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
