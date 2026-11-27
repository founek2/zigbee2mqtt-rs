// Aqara MCCGQ11LM — Door and window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_magnet.aq2"):
// fromZigbee lumi_basic + lumi_contact, meta.battery.voltageToPercentage {min: 2850, max: 3000}.

// lumi.numericAttributes2Payload for the keys this sensor reports (genBasic 0xFF01 struct).
fn lumi_attributes(data, options) {
    let p = #{};
    for key in data.keys() {
        let v = data[key];
        switch key {
            "0" => p.detection_period = v,
            "1" => {
                p.voltage = v;
                // option battery_voltage_range overrides the definition's range when valid
                let r = options.battery_voltage_range;
                let range = if type_of(r) == "map" && type_of(r.min) != "()" && type_of(r.max) != "()" && r.min < r.max {
                    [r.min, r.max]
                } else {
                    [2850, 3000]
                };
                p.battery = battery_voltage_to_percentage(v, range[0], range[1]);
            }
            "3" => p.device_temperature = v,
            "5" => p.power_outage_count = v - 1,
            // random values above 16 bit are sometimes sent through Lumi routers
            "6" => p.trigger_count = (v & 0xffff) - 1,
            "100" => p.contact = v == 0,
            "65281" => p += lumi_attributes(v, options),
        }
    }
    p
}

device(#{
    zigbee_model: ["lumi.sensor_magnet.aq2"],
    model: "MCCGQ11LM",
    vendor: "Aqara",
    description: "Door and window sensor",

    exposes: [
        e::battery(),
        e::contact(),
        e::device_temperature(),
        e::battery_voltage(),
        e::power_outage_count(false),
        e::trigger_count(),
    ],

    from_zigbee: [
        #{ cluster: "genBasic", types: ["attributeReport", "readResponse"], convert: |msg, meta| lumi_attributes(msg.data, meta.options) },
        // lumi_contact
        #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"], convert: |msg, meta| #{ contact: msg.data.onOff == 0 } },
    ],

    extend: [
        quirk_checkin_interval("1_HOUR"),
        force_power_source("Battery"),
        identify(#{ is_sleepy: true }),
    ],
});
