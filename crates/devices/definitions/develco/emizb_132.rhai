// Develco EMIZB-132 — Wattle AMS HAN power-meter sensor
// Port of the zigbee-herdsman-converters definition (src/devices/develco.ts, "EMIZB-132").

import "local";

device(#{
    zigbee_model: ["EMIZB-132"],
    model: "EMIZB-132",
    vendor: "Develco",
    description: "Wattle AMS HAN power-meter sensor",
    version: "0.0.2",
    ota: true,

    from_zigbee: [local::fz_metering_emizb132(), local::fz_electrical_measurement_emizb132()],

    extend: [
        develco::se_metering_cluster(),
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        quirk_add_endpoint_cluster(#{ endpoint_id: 2, input_clusters: ["haElectricalMeasurement"] }),
        numeric(#{ name: "power", cluster: "haElectricalMeasurement", attribute: "totalActivePower", description: "Total active power.", unit: "W", access: "STATE_GET", reporting: #{ min: 5, max: "1_HOUR", change: 1 } }),
        numeric(#{ name: "power_reactive", cluster: "haElectricalMeasurement", attribute: "totalReactivePower", description: "Total reactive power.", unit: "VAr", access: "STATE_GET", reporting: #{ min: 5, max: "1_HOUR", change: 1 } }),
        enum_lookup(#{ name: "interface_mode", cluster: "seMetering", attribute: "develcoInterfaceMode", description: "Specifies the configuration of the external HAN port interface.", entity_category: "config", access: "ALL", lookup: [["norwegian_han", 512], ["norwegian_han_extra_load", 513], ["aidon_meter", 514], ["kaifa_and_kamstrup", 515]], manufacturer_code: 4117 }),
        electricity_meter(#{ power: false, voltage: #{ divisor: 10 }, current: #{ divisor: 10 }, three_phase: true, energy: #{ divisor: 1000, multiplier: 1 }, produced_energy: #{ divisor: 1000, multiplier: 1 }, fz_metering: false, fz_electrical_measurement: false }),
    ],
});
