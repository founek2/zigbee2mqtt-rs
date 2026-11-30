// DIYRuZ DIYRuZ_RT — DiY CC2530 Zigbee 3.0 firmware
// Port of the zigbee-herdsman-converters definition (src/devices/diyruz.ts, "DIYRuZ_RT").

device(#{
    zigbee_model: ["DIYRuZ_RT"],
    model: "DIYRuZ_RT",
    vendor: "DIYRuZ",
    description: "DiY CC2530 Zigbee 3.0 firmware",

    exposes: [
        e::switch_(),
        e::temperature(),
    ],

    from_zigbee: [fz::on_off(), fz::temperature()],
    to_zigbee: [tz::on_off()],
});
