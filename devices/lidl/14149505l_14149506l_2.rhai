// Lidl 14149505L/14149506L_2 — Livarno Lux light bar RGB+CCT (black/white)
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "14149505L/14149506L_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_iystcadi" },
    ],
    model: "14149505L/14149506L_2",
    vendor: "Lidl",
    description: "Livarno Lux light bar RGB+CCT (black/white)",

    from_zigbee: [fz::on_off(), tuya::fz_led_controller(), fz::brightness()],
    to_zigbee: [tz::on_off(), tuya::tz_led_control()],

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: #{ modes: ["hs"], apply_red_fix: true } }),
    ],

    configure: [
        zcl::save_attributes("lightingColorCtrl", #{ colorCapabilities: 29 }, #{ endpoint: 1 }),
    ],
});
