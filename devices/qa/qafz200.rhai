// QA QAFZ200 — CCT light controller
// Port of the zigbee-herdsman-converters definition (src/devices/qa.ts, "QAFZ200").

device(#{
    fingerprint: [
        #{ model_id: "TS0502B", manufacturer_name: "_TZ3218_op6ztaju" },
    ],
    model: "QAFZ200",
    vendor: "QA",
    description: "CCT light controller",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, effect: false, do_not_disturb: false }),
    ],
});
