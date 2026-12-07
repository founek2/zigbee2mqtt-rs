// Modern extends local to herdsman's src/devices/pushok.ts (`pushokExtend`). Scripts use them
// with `import "local";` as `local::extended_temperature()`, `local::pulse_counter()`.

// pushokExtend.extendedTemperature: measuredValue / 100 plus the extra tenths of attribute 0xf001
fn extended_temperature() {
    extend(#{
        exposes: [e::numeric("temperature", access::STATE).with_unit("°C").with_description("Measured temperature value")],
        from_zigbee: [#{ cluster: "msTemperatureMeasurement", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.measuredValue;
                if v == () { return #{}; }
                let temperature = v / 100.0;
                let extra = msg.data["61441"];
                if extra != () { temperature += extra / 10.0; }
                #{ temperature: temperature }
            } }],
    })
}

// pushokExtend.pulseCounter: genAnalogOutput presentValue / applicationType
fn pulse_counter() {
    extend(#{
        exposes: [
            e::numeric("pulse_frequency", access::STATE_GET).with_unit("Hz").with_description("Pulse frequency (counter mode)"),
            e::numeric("pulse_count", access::STATE_GET).with_description("Total pulse count (counter mode)"),
        ],
        from_zigbee: [#{ cluster: "genAnalogOutput", types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let result = #{};
                if msg.data.presentValue != () { result.pulse_frequency = msg.data.presentValue; }
                if msg.data.applicationType != () { result.pulse_count = msg.data.applicationType; }
                result
            } }],
        to_zigbee: [#{ key: ["pulse_frequency", "pulse_count"],
            convert_get: |key, meta| [zcl::read("genAnalogOutput", [if key == "pulse_frequency" { "presentValue" } else { "applicationType" }])] }],
    })
}
