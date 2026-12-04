// OSRAM 4062172044776_3 — Zigbee 3.0 DALI CONV LI dimmer for DALI-based luminaires (with two devices)
// Port of the zigbee-herdsman-converters definition (src/devices/osram.ts, "4062172044776_3").

device(#{
    fingerprint: [
        #{ model_id: "Zigbee 3.0 DALI CONV LI", endpoints: [#{ id: 10 }, #{ id: 11 }, #{ id: 242 }] },
        #{ model_id: "Zigbee 3.0 DALI CONV LI\u0000", endpoints: [#{ id: 10 }, #{ id: 11 }, #{ id: 242 }] },
    ],
    model: "4062172044776_3",
    vendor: "OSRAM",
    description: "Zigbee 3.0 DALI CONV LI dimmer for DALI-based luminaires (with two devices)",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["l1", 10], ["l2", 11]] }),
        ledvance_light(#{ power_on_behavior: false, configure_reporting: true, endpoint_names: ["l1", "l2"] }),
    ],
});
