// Tuya TYZS1L — Led strip controller HSB
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TYZS1L").

device(#{
    zigbee_model: ["TS0503A"],
    model: "TYZS1L",
    vendor: "Tuya",
    description: "Led strip controller HSB",

    from_zigbee: [fz::on_off(), tuya::fz_led_controller()],
    to_zigbee: [tuya::tz_led_controller(), tz::ignore("transition"), tz::ignore("rate")],

    extend: [
        tuya::light(),
    ],
});
