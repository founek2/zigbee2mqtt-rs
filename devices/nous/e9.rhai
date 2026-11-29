// Nous E9 — Household combustible gas detector
// Port of the zigbee-herdsman-converters definition (src/devices/nous.ts).

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_qvxrkeif" },
    ],
    model: "E9",
    vendor: "Nous",
    description: "Household combustible gas detector",
    extend: [
        tuya::base(),
        tuya::datapoints([
        [1, "gas", "trueFalseEnum0"],  // gas_sensor_status, gas_detection_state
        [10, "warming_up", "raw"],  // preheat
        [11, "fault", "fault"],  // fault_alarm
        [12, "end_of_life", "trueFalseInvert"],  // lifecycle
        ]),
    ],
    exposes: [
        e::binary("gas", access::STATE, true, false).with_description("Indicates whether the device detected combustible gas (Methane) and the buzzer is ringing. Also triggers when the test button is pressed"),
        e::binary("warming_up", access::STATE, true, false).with_description("Sensor preheating status: Takes 3 mins to complete after power-on"),
        e::binary("fault", access::STATE, true, false).with_description("Sensor fault indicator").with_category("diagnostic"),
        e::binary("end_of_life", access::STATE, true, false).with_description("Indicates whether the sensor is past its certified service life (5 years) and should be replaced"),
    ],
});
