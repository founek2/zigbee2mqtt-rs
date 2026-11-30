// Tuya TS0603 — Garage door opener
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0603").

device(#{
    fingerprint: [
        #{ model_id: "TS0603", manufacturer_name: "_TZE608_c75zqghm" },
        #{ model_id: "TS0603", manufacturer_name: "_TZE608_fmemczv1" },
        #{ model_id: "TS0603", manufacturer_name: "_TZE608_xkr8gep3" },
        #{ model_id: "TS0603", manufacturer_name: "_TZE608_lapuuoke" },
    ],
    model: "TS0603",
    vendor: "Tuya",
    description: "Garage door opener",

    exposes: [
        e::binary("state", access::STATE_SET, true, false).with_description("Trigger the door movement"),
        e::binary("garage_door_contact", access::STATE, true, false).with_description("Indicates if the garage door contact is closed (= true) or open (= false)"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "state", "raw"],
            [3, "garage_door_contact", "trueFalseInvert"],
            [12, (), ()],
        ]),
    ],

    configure: [
        zcl::bind("genBasic", #{ endpoint: 1 }),
    ],
});
