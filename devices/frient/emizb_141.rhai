// Frient EMIZB-141 — Electricity meter interface 2 LED
// Port of the zigbee-herdsman-converters definition (src/devices/frient.ts, "EMIZB-141").

device(#{
    zigbee_model: ["EMIZB-141"],
    model: "EMIZB-141",
    vendor: "Frient",
    description: "Electricity meter interface 2 LED",
    ota: true,

    extend: [
        electricity_meter(#{ cluster: "metering", power: #{ divisor: 1000, multiplier: 1 }, energy: #{ divisor: 1000, multiplier: 1 } }),
        battery(),
        develco::se_metering_cluster(),
        develco::gen_basic_cluster(),
        develco::read_gen_basic_primary_versions(),
        numeric(#{ name: "pulse_configuration", cluster: "seMetering", attribute: "develcoPulseConfiguration", description: "Pulses per kwh. Default 1000 imp/kWh. Range 0 to 65535", access: "ALL", value_min: 0, value_max: 65535 }),
        numeric(#{ name: "current_summation", cluster: "seMetering", attribute: "develcoCurrentSummation", description: "Current summation value sent to the display. e.g. 570 = 0,570 kWh", access: "SET", value_min: 0, value_max: 268435455 }),
    ],
});
