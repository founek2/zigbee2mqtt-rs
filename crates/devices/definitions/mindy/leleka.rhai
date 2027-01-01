// MindY Leleka — Advanced Environmental Monitoring Device
// Port of the zigbee-herdsman-converters definition (src/devices/mindy.ts, "Leleka").

device(#{
    zigbee_model: ["Leleka"],
    model: "Leleka",
    vendor: "MindY",
    description: "Advanced Environmental Monitoring Device",
    version: "0.0.1",
    ota: true,

    exposes: [
        e::text("last_boot", access::STATE_GET).with_description("Device boot date and time").with_category("diagnostic"),
        e::binary("wifi", access::ALL, "ON", "OFF").with_description("Device WiFi state").with_category("config"),
        e::text("ip_address", access::STATE).with_description("Device IP address").with_category("diagnostic"),
    ],

    from_zigbee: [
        #{ cluster: "genTime", types: ["readResponse"],
           // seconds since 2000-01-01 UTC
           convert: |msg, meta| if js_truthy(msg.data.lastSetTime) { #{ last_boot: date_iso((946684800 + msg.data.lastSetTime) * 1000) } } },
        #{ cluster: "genBasic", types: ["readResponse"],
           convert: |msg, meta| {
               let ip = msg.data.locationDesc;
               if js_truthy(ip) {
                   ip.trim();
                   #{ ip_address: ip, wifi: if ip.len() > 0 { "ON" } else { "OFF" } }
               }
           } },
    ],
    to_zigbee: [
        #{ key: ["last_boot"], convert_get: |key, meta| [zcl::read("genTime", ["lastSetTime"])] },
        // the write, then three reads of the result 10 s apart, whose failures are ignored
        #{ key: ["wifi"],
           convert_set: |key, value, meta| {
               let read = zcl::optional(zcl::read("genBasic", ["locationDesc"]));
               [
                   zcl::write("genBasic", [["locationDesc", if value == "ON" { "1" } else { "0" }]]),
                   read,
                   zcl::timer("wifi_read_2", 10000, zcl::attempt([read, zcl::timer("wifi_read_3", 10000, read)])),
               ]
           },
           convert_get: |key, meta| [zcl::read("genBasic", ["locationDesc"])] },
    ],

    extend: [
        extend(#{
            options: [e::numeric("last_boot_update_poll_interval", access::STATE_SET).with_description("Interval for request boot datetime from device. (default 60 seconds)").with_value_min(10)],
            poll: #{ interval: 60, option: "last_boot_update_poll_interval", actions: [
                zcl::read("genTime", ["lastSetTime"], #{ endpoint: 1 }),
                zcl::read("genBasic", ["locationDesc"], #{ endpoint: 1 }),
            ] },
        }),
        temperature(),
        humidity(),
        pressure(),
        numeric(#{ name: "co2", cluster: "msCO2", label: "CO2", attribute: "measuredValue", reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 5e-05 }, description: "Measured value", unit: "ppm", scale: 1e-06, access: "STATE_GET" }),
        illuminance(),
        light(#{ configure_reporting: true, power_on_behavior: false, effect: false }),
        identify(),
        numeric(#{ name: "read_interval", unit: "seconds", value_min: 5, value_max: 600, access: "ALL", cluster: "genBasic", attribute: #{ id: 512, type: 33 }, description: "Read interval of sensors. Default 30", entity_category: "config" }),
        binary(#{ name: "night_mode", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genBasic", attribute: #{ id: 576, type: 16 }, description: "Turn OFF LED at night" }),
        numeric(#{ name: "night_on_time", unit: "Hr", value_min: 0, value_max: 23, cluster: "genBasic", attribute: #{ id: 577, type: 32 }, description: "Night mode activation time" }),
        numeric(#{ name: "night_off_time", unit: "Hr", value_min: 0, value_max: 23, cluster: "genBasic", attribute: #{ id: 578, type: 32 }, description: "Night mode deactivation time" }),
        binary(#{ name: "co2_control", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 544, type: 16 }, description: "Enable CO2 bind-control" }),
        binary(#{ name: "co2_invert", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 545, type: 16 }, description: "Invert CO2 control logic" }),
        numeric(#{ name: "co2_level_high", unit: "ppm", access: "ALL", cluster: "msCO2", attribute: #{ id: 546, type: 33 }, description: "High CO2 threshold", precision: 0, value_min: 400, value_max: 2000 }),
        numeric(#{ name: "co2_level_low", unit: "ppm", access: "ALL", cluster: "msCO2", attribute: #{ id: 547, type: 33 }, description: "Low CO2 threshold", precision: 0, value_min: 400, value_max: 2000 }),
        binary(#{ name: "co2_auto_calibration", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 562, type: 16 }, description: "Automatic self calibration", entity_category: "config" }),
        numeric(#{ name: "co2_forced_recalibration", unit: "ppm", value_min: 0, value_max: 5000, cluster: "msCO2", attribute: #{ id: 561, type: 33 }, description: "Start FRC by setting the value", entity_category: "config" }),
        binary(#{ name: "co2_factory_reset", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msCO2", attribute: #{ id: 560, type: 16 }, description: "Factory Reset CO2 sensor", entity_category: "config" }),
        binary(#{ name: "lux_control", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msIlluminanceMeasurement", attribute: #{ id: 544, type: 16 }, description: "Enable illuminance bind-control" }),
        binary(#{ name: "lux_invert", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "msIlluminanceMeasurement", attribute: #{ id: 545, type: 16 }, description: "Invert illuminance control logic" }),
        numeric(#{ name: "lux_level_high", unit: "lx", access: "ALL", cluster: "msIlluminanceMeasurement", attribute: #{ id: 546, type: 33 }, description: "High illuminance threshold", value_min: 100, value_max: 10000, precision: 0 }),
        numeric(#{ name: "lux_level_low", unit: "lx", access: "ALL", cluster: "msIlluminanceMeasurement", attribute: #{ id: 547, type: 33 }, description: "Low illuminance threshold", value_min: 100, value_max: 10000, precision: 0 }),
        numeric(#{ name: "offset_illuminance", unit: "lx", value_min: -500, value_max: 500, value_step: 1, scale: 1, access: "ALL", cluster: "msIlluminanceMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust illuminance", entity_category: "config" }),
        enum_lookup(#{ name: "temperature_sensor", lookup: [["CPU", 0], ["SCD4X", 1], ["BMP280", 2]], cluster: "msTemperatureMeasurement", attribute: #{ id: 529, type: 32 }, description: "Active temperature sensor", entity_category: "config" }),
        numeric(#{ name: "offset_temperature", unit: "°C", value_min: -50, value_max: 50, value_step: 0.1, scale: 10, access: "ALL", cluster: "msTemperatureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust temperature", entity_category: "config" }),
        numeric(#{ name: "offset_humidity", unit: "%", value_min: -50, value_max: 50, value_step: 0.1, scale: 10, access: "ALL", cluster: "msRelativeHumidity", attribute: #{ id: 528, type: 41 }, description: "Adjust humidity", entity_category: "config" }),
        numeric(#{ name: "offset_pressure", unit: "kPa", value_min: -100, value_max: 100, value_step: 0.01, scale: 100, access: "ALL", cluster: "msPressureMeasurement", attribute: #{ id: 528, type: 41 }, description: "Adjust pressure", entity_category: "config" }),
    ],

    configure: [
        zcl::computed(|meta| {
            // each manufacturer specific attribute read by itself
            let reads = [];
            for pair in [["genBasic", [0x0200, 0x0240, 0x0241, 0x0242]], ["msCO2", [0x0220, 0x0221, 0x0222, 0x0223, 0x0230, 0x0231, 0x0232]],
                         ["msIlluminanceMeasurement", [0x0220, 0x0221, 0x0222, 0x0223, 0x0210]], ["msTemperatureMeasurement", [0x0210, 0x0211]],
                         ["msRelativeHumidity", [0x0210]], ["msPressureMeasurement", [0x0210]]] {
                for id in pair[1] { reads.push(zcl::read(pair[0], [id], #{ endpoint: 1 })); }
            }
            reads
        }),
    ],
});
