// LifeControl MCLH-08 — Air quality sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lifecontrol.ts, "MCLH-08").

device(#{
    zigbee_model: ["VOC_Sensor"],
    model: "MCLH-08",
    vendor: "LifeControl",
    description: "Air quality sensor",

    extend: [
        // airQuality: all four values in the attributes of msTemperatureMeasurement (herdsman
        // publishes NaN / undefined for the ones a report lacks; nothing is published for them here)
        extend(#{
            exposes: [e::temperature(), e::humidity(),
                      e::numeric("voc", access::STATE).with_label("VOC").with_unit("ppb").with_description("Measured VOC value"),
                      e::numeric("eco2", access::STATE).with_label("PPM").with_unit("ppm").with_description("Measured eCO2 value")],
            from_zigbee: [#{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"],
                convert: |msg, meta| {
                    let d = msg.data;
                    let result = #{};
                    if d.measuredValue != () {
                        let t = d.measuredValue;
                        result.temperature = (if t < -1000 { -(t + 32767) * 5 / 3.0 } else { t.to_float() }) / 100.0;
                    }
                    if d.minMeasuredValue != () { result.humidity = d.minMeasuredValue / 100.0; }
                    if d.maxMeasuredValue != () { result.eco2 = d.maxMeasuredValue; }
                    if d.tolerance != () { result.voc = d.tolerance; }
                    result
                } }],
        }),
        battery(#{ dont_divide_percentage: true, percentage_reporting: false }),
    ],
});
