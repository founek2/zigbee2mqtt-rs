// Third Reality 3RAP0149BZ — Smart Filter Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RAP0149BZ").
//
// `conditionalPressure()`: m.pressure() whose expose and configure are there only when the
// device has msPressureMeasurement (the expose also on the dummy device). The configure is
// m.pressure()'s: bind, report and read on every endpoint with the cluster.

device(#{
    zigbee_model: ["3RAP0149BZ"],
    model: "3RAP0149BZ",
    vendor: "Third Reality",
    description: "Smart Filter Sensor",
    version: "0.0.1",
    ota: true,

    extend: [
        battery(),
        numeric(#{ name: "dirty_level", unit: "%", cluster: "genAnalogInput", attribute: "presentValue", description: "Measure dirty level", access: "STATE_GET" }),
        without_configure(without_exposes(pressure())),
        extend(#{
            exposes: |device, options| {
                if is_dummy_device(device) || device.endpoints.some(|ep| 0x0403 in ep.input_clusters) {
                    [e::numeric("pressure", access::STATE_GET).with_unit("hPa").with_description("The measured atmospheric pressure")]
                } else {
                    []
                }
            },
            configure: [zcl::computed(|meta| {
                if meta.device.endpoints.some(|ep| 0x0403 in ep.input_clusters) {
                    [zcl::setup_reporting(#{ cluster: "msPressureMeasurement", attribute: "measuredValue",
                                             config: #{ min: "10_SECONDS", max: "1_HOUR", change: 5 }, access: "STATE_GET" })]
                } else {
                    []
                }
            })],
        }),
    ],
});
