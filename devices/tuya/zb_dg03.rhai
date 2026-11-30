// Spacetronik ZB-DG03 — LPG gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZB-DG03").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_v6iczj35" },
    ],
    model: "ZB-DG03",
    vendor: "Spacetronik",
    description: "LPG gas sensor",

    exposes: [
        e::gas(),
        e::binary("preheat", access::STATE, true, false).with_description("Sensor preheat active"),
        e::enum_("fault", access::STATE, ["none", "fault", "serious_fault", "sensor_fault", "probe_fault", "power_fault"]).with_description("Fault status of the device (none = no fault)"),
        e::binary("lifecycle", access::STATE, true, false).with_description("Sensor lifetime limit"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true, query_on_configure: true }),
        tuya::datapoints([
            [1, "gas", "trueFalseEnum0"],
            [10, "preheat", "trueFalse1"],
            [11, "fault", #{ lookup: #{ "none": 0, "fault": 1, "serious_fault": 2, "sensor_fault": 3, "probe_fault": 4, "power_fault": 5 } }],
            [12, "lifecycle", "trueFalse0"],
        ]),
    ],
});
