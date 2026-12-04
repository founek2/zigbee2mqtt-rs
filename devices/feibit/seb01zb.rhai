// Feibit SEB01ZB — SOS button
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SEB01ZB").

device(#{
    zigbee_model: ["FNB56-SOS03FB1.5"],
    model: "SEB01ZB",
    vendor: "Feibit",
    description: "SOS button",

    exposes: [
        e::binary("sos", access::STATE, true, false).with_label("SOS").with_description("SOS alarm"),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_sos_alarm_2(), fz::battery()],
});
