// SmartThings STSS-PRES-001 — Presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "STSS-PRES-001").

import "local";

device(#{
    zigbee_model: ["PGC410EU", "PGC410"],
    model: "STSS-PRES-001",
    vendor: "SmartThings",
    description: "Presence sensor",

    exposes: [
        e::battery(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
    ],

    from_zigbee: [local::fz_presence("manuSpecificSmartThingsArrivalSensor", ["commandArrivalSensorNotify"]), fz::battery()],

    extend: [
        custom_cluster("manuSpecificSmartThingsArrivalSensor", 64517, #{  }, #{ manufacturer_code: 4362, commands_response: #{ "arrivalSensorNotify": #{ id: 1, parameters: [] } } }),
    ],
});
