// Zemismart ZMO-606-20A — Smart 20A outlet
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZMO-606-20A").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_b1q8kwmh" },
    ],
    model: "ZMO-606-20A",
    vendor: "Zemismart",
    description: "Smart 20A outlet",

    extend: [
        identify(),
        tuya::base(),
        tuya::on_off(#{ indicator_mode: true, on_off_countdown: true, child_lock: true }),
    ],
});
