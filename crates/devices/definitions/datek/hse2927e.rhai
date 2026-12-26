// Datek HSE2927E — Eva motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/datek.ts, "HSE2927E").

device(#{
    zigbee_model: ["Motion Sensor"],
    model: "HSE2927E",
    vendor: "Datek",
    description: "Eva motion sensor",

    exposes: [
        e::temperature(),
        e::occupancy(),
        e::battery_low(),
        e::binary("led_on_motion", access::ALL, true, false).with_description("Enable/disable LED on motion"),
        e::numeric("occupancy_timeout", access::ALL).with_unit("s").with_value_min(0).with_value_max(65535),
    ],

    from_zigbee: [
        fz::battery(),
        fz::occupancy(),
        fz::occupancy_timeout(),
        fz::temperature(),
        fz::ias_enroll(),
        fz::ias_occupancy_alarm_1(),
        fz::ias_occupancy_alarm_1_report(),
                #{ cluster: "ssIasZone", types: ["attributeReport", "readResponse"],
                   convert: |msg, meta| if "ledOnMotion" in msg.data { #{ led_on_motion: msg.data.ledOnMotion == true } } else { #{} } },
    ],
    to_zigbee: [
        tz::occupancy_timeout(),
                #{ key: ["led_on_motion"],
                   convert_set: |key, value, meta| #{
                       actions: [zcl::write("ssIasZone", [["ledOnMotion", value == true]], #{ manufacturer_code: 0x1337 })],
                       state: #{ led_on_motion: value },
                   },
                   convert_get: |key, meta| [zcl::read("ssIasZone", ["ledOnMotion"], #{ manufacturer_code: 0x1337 })] },
    ],

    extend: [
        illuminance(),
        custom_cluster("ssIasZone", 1280, #{ "ledOnMotion": #{ id: 16384, type: 16, write: true } }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msOccupancySensing", #{ endpoint: 1 }),
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::report("msOccupancySensing", "occupancy", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
                zcl::report("ssIasZone", "ledOnMotion", 0, 3600, 0, #{ manufacturer_code: 0x1337, endpoint: 1 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 1 }),
        zcl::read("msOccupancySensing", ["pirOToUDelay"], #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["ledOnMotion"], #{ manufacturer_code: 0x1337, endpoint: 1 }),
    ],
});
