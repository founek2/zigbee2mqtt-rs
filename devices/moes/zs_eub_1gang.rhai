// Moes ZS-EUB_1gang — Wall light switch (1 gang)
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZS-EUB_1gang").

device(#{
    fingerprint: [
        #{ model_id: "TS0011", manufacturer_name: "_TZ3000_hhiodade" },
    ],
    model: "ZS-EUB_1gang",
    vendor: "Moes",
    description: "Wall light switch (1 gang)",

    extend: [
        tuya::base(),
        tuya::on_off(#{ backlight_mode_off_normal_inverted: true }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
