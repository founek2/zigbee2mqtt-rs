// ShinaSystem WCM-300Z — SiHAS 4-gang wall outlet
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "WCM-300Z").

device(#{
    zigbee_model: ["WCM-300Z"],
    model: "WCM-300Z",
    vendor: "ShinaSystem",
    description: "SiHAS 4-gang wall outlet",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["p1", 2], ["p2", 3], ["p3", 4], ["p4", 5]] }),
        on_off(#{ endpoint_names: ["p1", "p2", "p3", "p4"], power_on_behavior: false }),
        electricity_meter(#{ endpoint_names: ["p1", "p2", "p3", "p4"], cluster: "metering" }),
        binary(#{ name: "button_lock_mode", value_on: ["lock", 1], value_off: ["unlock", 0], cluster: "genOnOff", attribute: #{ id: 36878, type: 32 }, description: "Enables/disables the physical input lock for Button 1.", endpoint_name: "p1" }),
        binary(#{ name: "button_lock_mode", value_on: ["lock", 1], value_off: ["unlock", 0], cluster: "genOnOff", attribute: #{ id: 36878, type: 32 }, description: "Enables/disables the physical input lock for Button 2.", endpoint_name: "p2" }),
        binary(#{ name: "button_lock_mode", value_on: ["lock", 1], value_off: ["unlock", 0], cluster: "genOnOff", attribute: #{ id: 36878, type: 32 }, description: "Enables/disables the physical input lock for Button 3.", endpoint_name: "p3" }),
        binary(#{ name: "button_lock_mode", value_on: ["lock", 1], value_off: ["unlock", 0], cluster: "genOnOff", attribute: #{ id: 36878, type: 32 }, description: "Enables/disables the physical input lock for Button 4.", endpoint_name: "p4" }),
    ],
});
