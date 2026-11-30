// MiBoxer FUT038Z — RGBW LED controller
// Port of the zigbee-herdsman-converters definition (src/devices/miboxer.ts, "FUT038Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0504B", manufacturer_name: "_TZ3210_ttkgurpb" },
    ],
    model: "FUT038Z",
    vendor: "MiBoxer",
    description: "RGBW LED controller",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: true }),
    ],
});
