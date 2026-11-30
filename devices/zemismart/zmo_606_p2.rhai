// Zemismart ZMO-606-P2 — Smart 2 poles outlet (20A + 10A)
// Port of the zigbee-herdsman-converters definition (src/devices/zemismart.ts, "ZMO-606-P2").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_xeumnff9" },
    ],
    model: "ZMO-606-P2",
    vendor: "Zemismart",
    description: "Smart 2 poles outlet (20A + 10A)",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        identify(),
        tuya::base(),
        tuya::on_off(#{ indicator_mode: true, on_off_countdown: true, child_lock: true, endpoints: ["l1", "l2"] }),
    ],
});
