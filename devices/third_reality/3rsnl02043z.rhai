// Third Reality 3RSNL02043Z — Zigbee multi-function night light
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSNL02043Z").

device(#{
    zigbee_model: ["3RSNL02043Z"],
    model: "3RSNL02043Z",
    vendor: "Third Reality",
    description: "Zigbee multi-function night light",
    ota: true,

    exposes: [
        e::occupancy(),
    ],

    from_zigbee: [#{ cluster: "r3Specialcluster", types: ["attributeReport"],
           // attribute 2 (not in the custom cluster) holds the zone status
           convert: |msg, meta| #{ occupancy: ((msg.data["2"] ?? 0) & 1) > 0 } }, fz::ias_occupancy_alarm_1_report()],

    extend: [
        light(#{ color: true }),
        custom_cluster("r3Specialcluster", 64512, #{ "coldDownTime": #{ id: 3, type: 33 }, "localRoutinTime": #{ id: 4, type: 33 }, "luxThreshold": #{ id: 5, type: 33 } }, #{ manufacturer_code: 4877 }),
        illuminance(),
        force_power_source("Mains (single phase)"),
    ],
});
