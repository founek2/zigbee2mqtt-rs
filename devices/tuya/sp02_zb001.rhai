// iAlarm SP02-ZB001 — Infrared motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "SP02-ZB001").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_mgxy2d9f" },
    ],
    model: "SP02-ZB001",
    vendor: "iAlarm",
    description: "Infrared motion sensor",

    exposes: [
        e::tamper(),
        e::battery(),
        e::occupancy(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "occupancy", "trueFalse0"],
            [4, "battery", "raw"],
            [5, "tamper", "raw"],
        ]),
    ],
});
