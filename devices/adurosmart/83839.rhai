// AduroSmart 83839 — ERIA Mini Built-in On/Off Relay
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "83839").

device(#{
    fingerprint: [
        #{ model_id: "ONOFF_METER_RELAY", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "ONOFF_METER_RELAY", manufacturer_name: "ERIA" },
        #{ model_id: "ONOFF_METER_RELAY", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "83839",
    vendor: "AduroSmart",
    description: "ERIA Mini Built-in On/Off Relay",

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
        extend(#{ configure: [zcl::bind("genOnOff", #{ endpoint: 1 }), zcl::report("genOnOff", "onOff", 0, 300, 1, #{ endpoint: 1 })] }),
        electricity_meter(#{ cluster: "electrical", energy: false, power: #{ multiplier: 1, divisor: 10, min: 0, max: 300, change: 0.1 }, current: #{ multiplier: 1, divisor: 1000, min: 0, max: 300, change: 0.01 }, voltage: #{ multiplier: 1, divisor: 100, min: 0, max: 300, change: 0.01 } }),
    ],
});
