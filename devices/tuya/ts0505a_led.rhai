// Tuya TS0505A_led — RGB+CCT LED
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0505A_led").

device(#{
    fingerprint: [
        #{ model_id: "TS0505A", manufacturer_name: "_TZ3000_sosdczdl" },
    ],
    model: "TS0505A_led",
    vendor: "Tuya",
    description: "RGB+CCT LED",

    from_zigbee: [fz::on_off(), tuya::fz_led_controller(), fz::brightness()],
    to_zigbee: [tz::on_off(), tuya::tz_led_control()],

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] } }),
    ],
});
