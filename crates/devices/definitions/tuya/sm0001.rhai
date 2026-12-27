// Tuya SM0001 — Switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SM0001").

device(#{
    zigbee_model: ["SM0001"],
    model: "SM0001",
    vendor: "Tuya",
    description: "Switch",
    white_label: [
        #{ vendor: "Zemismart", model: "ZM-H7", description: "Hand wave wall smart switch", fingerprint: [#{ manufacturer_name: "_TZ3000_jcqs2mrv" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{}),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
