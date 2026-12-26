// KMPCIL KMPCIL-tag-001 — Arrival sensor
// Port of the zigbee-herdsman-converters definition (src/devices/kmpcil.ts, "KMPCIL-tag-001").
// Each binary input or battery report means presence (`handleKmpcilPresence`, base module
// `local`); the binary input's bits are the power mode, vibration and occupancy.

import "local";

device(#{
    zigbee_model: ["tagv1"],
    model: "KMPCIL-tag-001",
    vendor: "KMPCIL",
    description: "Arrival sensor",

    exposes: [
        e::battery(),
        e::binary("presence", access::STATE, true, false).with_description("Indicates whether the device detected presence"),
        e::binary("power_state", access::STATE, true, false),
        e::occupancy(),
        e::binary("vibration", access::STATE, true, false).with_description("Indicates whether the device detected vibration"),
        e::temperature(),
    ],

    from_zigbee: [
        #{ cluster: "genBinaryInput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let payload = #{ presence: true };
               let value = msg.data.presentValue;
               if value != () {
                   payload.power_state = (value & 0x01) > 0;
                   payload.occupancy = (value & 0x04) > 0;
                   payload.vibration = (value & 0x02) > 0;
               }
               payload
           } },
        #{ cluster: "genPowerCfg", types: ["attributeReport", "readResponse"], options: local::presence_options(),
           convert: |msg, meta| {
               let payload = #{ presence: true };
               if msg.data.batteryVoltage != () {
                   payload.voltage = msg.data.batteryVoltage * 100;
                   payload.battery = battery_voltage_to_percentage(payload.voltage, "3V_1500_2800");
               }
               payload
           } },
        fz::temperature(),
    ],
    responders: [local::presence_responder("genBinaryInput"), local::presence_responder("genPowerCfg")],

    configure: [
        // the pauses give a repeater time to pass the requests on
        zcl::wait(2000),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::wait(2000),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::wait(2000),
        zcl::bind("genBinaryInput", #{ endpoint: 1 }),
        zcl::wait(1000),
        zcl::report("genPowerCfg", "batteryVoltage", 0, 10, 1, #{ endpoint: 1 }),
        zcl::wait(1000),
        zcl::report("genBinaryInput", "presentValue", 0, 300, 1, #{ endpoint: 1 }),
        zcl::wait(1000),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::read("genBinaryInput", ["presentValue"], #{ endpoint: 1 }),
    ],
});
