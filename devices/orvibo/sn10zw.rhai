// ORVIBO SN10ZW — Occupancy sensor
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "SN10ZW").

device(#{
    zigbee_model: ["131c854783bc45c9b2ac58088d09571c", "b2e57a0f606546cd879a1a54790827d6", "585fdfb8c2304119a2432e9845cf2623"],
    model: "SN10ZW",
    vendor: "ORVIBO",
    description: "Occupancy sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1_with_timeout(), fz::battery()],
});
