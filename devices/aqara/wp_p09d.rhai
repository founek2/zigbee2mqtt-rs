// Aqara WP-P09D — Wall outlet H2 UK
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.aeu002").
// The haElectricalMeasurement endpoints do not line up with the on/off ones: endpoint 1 measures
// the whole outlet, 2 socket 1 + USB, 3 socket 2.

device(#{
    zigbee_model: ["lumi.plug.aeu002"],
    model: "WP-P09D",
    vendor: "Aqara",
    description: "Wall outlet H2 UK",
    ota: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["usb", 3]] }),
        force_power_source("Mains (single phase)"),
        lumi::zigbee_ota(),
        lumi::on_off(#{ endpoint_names: ["1", "2", "usb"], power_outage_memory: "enum", device_temperature: false }),
        numeric(#{ name: "power", cluster: "haElectricalMeasurement", attribute: "activePower", endpoint_names: ["1"], label: "Power", description: "Total power consumption of the outlet", unit: "W", access: access::STATE }),
        numeric(#{ name: "power", cluster: "haElectricalMeasurement", attribute: "activePower", endpoint_names: ["2"], label: "Power socket 1 + USB", description: "Combined power consumption of socket 1 and the USB ports", unit: "W", access: access::STATE }),
        numeric(#{ name: "power", cluster: "haElectricalMeasurement", attribute: "activePower", endpoint_names: ["usb"], label: "Power socket 2", description: "Power consumption of socket 2", unit: "W", access: access::STATE }),
        lumi::electricity_meter(#{ voltage: false }),
        lumi::multi_click(#{ description: "Multi-click mode for the socket 1 button", endpoint_name: "1" }),
        lumi::multi_click(#{ description: "Multi-click mode for the socket 2 button", endpoint_name: "2" }),
        lumi::action(#{ endpoint_names: ["1", "2"], action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]] }),
        lumi::child_lock(#{ description: "Disables the socket 1 button", endpoint_name: "1" }),
        lumi::child_lock(#{ description: "Disables the socket 2 button", endpoint_name: "2" }),
        // STATE_SET: reading it back failed on this device (herdsman#11123)
        lumi::overload_protection(#{ value_max: 3250, access: access::STATE_SET }),
        lumi::led_indicator(),
        lumi::flip_indicator_light(),
        identify(),
    ],
});
