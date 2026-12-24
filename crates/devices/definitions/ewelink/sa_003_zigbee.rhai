// eWeLink SA-003-Zigbee — Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "SA-003-Zigbee").

device(#{
    zigbee_model: ["SA-003-Zigbee"],
    model: "SA-003-Zigbee",
    vendor: "eWeLink",
    description: "Zigbee smart plug",

    extend: [
        on_off(#{ power_on_behavior: false, skip_duplicate_transaction: true, configure_reporting: false }),
        skip_default_response(),
    ],

    configure: [
        // The bind may fail: some repeaters advertise genOnOff but don't support it
        // (https://github.com/Koenkk/zigbee2mqtt/issues/19865); herdsman only logs it at debug level.
        zcl::attempt([zcl::bind("genOnOff", #{ endpoint: 1 })]),
    ],
});
