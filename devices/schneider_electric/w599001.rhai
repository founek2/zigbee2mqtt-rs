// Schneider Electric W599001 — Wiser smoke alarm
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "W599001").

device(#{
    zigbee_model: ["W599001", "W599501", "755WSA"],
    model: "W599001",
    vendor: "Schneider Electric",
    description: "Wiser smoke alarm",
    white_label: [
        #{ vendor: "Schneider Electric", model: "W599501", description: "Wiser smoke alarm", fingerprint: [#{ model_id: "W599501" }] },
        #{ vendor: "Schneider Electric", model: "755WSA", description: "Clipsal Wiser smoke alarm", fingerprint: [#{ model_id: "755WSA" }] },
    ],
    ota: true,

    extend: [
        battery(#{ voltage: true, voltage_reporting: true }),
        temperature(),
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "tamper", "battery_low", "test"], zone_status_reporting: true, manufacturer_zone_attributes: [#{ bit: 1, name: "heat", value_on: true, value_off: false, description: "Indicates whether the device has detected high temperature" }, #{ bit: 11, name: "hush", value_on: true, value_off: false, description: "Indicates whether the device is in hush mode", entity_category: "diagnostic" }] }),
    ],
});
