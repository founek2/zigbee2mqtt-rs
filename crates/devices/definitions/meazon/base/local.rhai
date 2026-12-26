// lib of src/devices/meazon.ts, shared by the Meazon meters.

// `meazonExtend.meazonSeMeteringCluster()`
fn se_metering_cluster() {
    custom_cluster("seMetering", 1794, #{ "atr1": #{ id: 4101, type: 37 }, "lineFrequency": #{ id: 8192, type: 41 } })
}

// `fzLocal.meazon_meter`; the deprecated keys are published too
fn fz_meter() {
    #{ cluster: "seMetering", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let data = msg.data;
           let result = #{};
           // typo on property name to stick with zcl definition
           if data.inletTempreature != () {
               result.inlet_temperature = precision_round(data.inletTempreature, 2);
               result.inletTemperature = result.inlet_temperature;
           }
           if data.status != () { result.status = precision_round(data.status, 2); }
           if data.lineFrequency != () {
               result.line_frequency = precision_round(data.lineFrequency / 100.0, 2);
               result.linefrequency = result.line_frequency;
           }
           if data["8193"] != () { result.power = precision_round(data["8193"], 2); }
           if data["8196"] != () { result.voltage = precision_round(data["8196"], 2); }
           if data["8213"] != () { result.voltage = precision_round(data["8213"], 2); }
           if data["8199"] != () { result.current = precision_round(data["8199"], 2); }
           if data["8216"] != () { result.current = precision_round(data["8216"], 2); }
           if data["8202"] != () {
               result.reactive_power = precision_round(data["8202"], 2);
               result.reactivepower = result.reactive_power;
           }
           if data["12288"] != () {
               result.energy_consumed = precision_round(data["12288"], 2);
               result.energyconsumed = result.energy_consumed;
               result.energy = result.energy_consumed;
           }
           if data["12291"] != () {
               result.energy_produced = precision_round(data["12291"], 2);
               result.energyproduced = result.energy_produced;
           }
           if data["12294"] != () {
               result.reactive_summation = precision_round(data["12294"], 2);
               result.reactivesummation = result.reactive_summation;
           }
           if data["16408"] != () {
               result.measure_serial = precision_round(data["16408"], 2);
               result.measureserial = result.measure_serial;
           }
           result
       } }
}

// Meazon's manufacturer code on the meter's endpoint, for the configure's metering steps; they ask
// for a default response
fn metering_options() { #{ manufacturer_code: 4406, disable_default_response: false, endpoint: 10 } }

fn write_atr1() { zcl::write("seMetering", [["atr1", 0x063e]], metering_options()) }

fn report_line_frequency() { zcl::report("seMetering", "lineFrequency", 1, 300, 1, metering_options()) }
