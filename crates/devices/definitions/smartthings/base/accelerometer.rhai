// SmartThings multipurpose sensors (smartthings.ts)

// fzLocal.acceleration: the axes are mapped as in the SmartThings DTH
// (smartsense-multi-sensor.groovy#L222: x = z, y = y, z = -x)
fn fz_acceleration() {
    #{ cluster: "manuSpecificSamsungAccelerometer", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let payload = #{};
           if msg.data.acceleration != () { payload.moving = msg.data.acceleration == 1; }
           if msg.data.zAxis != () { payload.x_axis = msg.data.zAxis; }
           if msg.data.yAxis != () { payload.y_axis = msg.data.yAxis; }
           if msg.data.xAxis != () { payload.z_axis = -msg.data.xAxis; }
           payload
       } }
}
