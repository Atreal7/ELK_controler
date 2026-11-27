use zbus::fdo::{ObjectManagerProxy};
use zbus::{Connection, Proxy, Result};
use tokio::time::{sleep, Duration};
use std::collections::HashMap;
use zbus::zvariant::Variant;
use std::{vec};

// Generic hardcoded consts cause im lazy
const GATT_PATH_END:&str = "/service0005/char000b";

pub struct LedController<'a>{
    gatt_proxy:Proxy<'a>
}


// Actually Implement the traits
impl <'a>LedController <'a>{

//
//
// Random helper functions that are private
//
async fn check_devices(connection:&Connection, bluez_manager_proxy:&ObjectManagerProxy<'_>) -> Result<String>{

    let managed_obj = bluez_manager_proxy.get_managed_objects().await?;

    // Try find the basterd
    let mut devices = Vec::new();
    for map in &managed_obj{
        let name = map.0.as_str();
        for (interface, _) in map.1{ // The services the path supports
            if interface.to_string() == "org.bluez.Device1"{
                devices.push(name);
            }
        };
    };

    // Try figure out their names

    for device in devices{
        let device_name:Proxy = Proxy::new(
        &connection,
        "org.bluez",
        device,
        "org.bluez.Device1",
        ).await?;

        let alias: Result<String>  = device_name.get_property("Alias").await;

        if alias.as_ref().is_ok_and(|n| *n =="ELK-BLEDOB"){
            println!("Correct is {:?}", alias);
            return Ok(device.to_string());
        }
        println!("{:?}", alias);
    }

    return Err(zbus::Error::Failure("No matching device".into()));
}

pub async fn get_connection(connection:&Connection, bluez_manager_proxy:&ObjectManagerProxy<'_>)-> Result<String>{
    let mut device_path: String = "".to_string();
    for _n in 0..999{
        let result: std::prelude::v1::Result<String, zbus::Error> = Self::check_devices(connection,bluez_manager_proxy).await;
        if let Ok(path) = result{
            device_path = path;
            break;
        }
        sleep(Duration::from_millis(500)).await;
    }
    if device_path == ""{
        print!("Failed to find device");
        return Err(zbus::Error::Failure("Failed to find device".into()));
    }
    
    

    let bluetooth_proxy:Proxy = Proxy::new(
        &connection,
        "org.bluez",
        device_path.clone(),
        "org.bluez.Device1",
    ).await?;
    let result: zbus::Result<()> = bluetooth_proxy.call("Connect", &()).await;
    println!("{:?}",result);
    
    println!("HopeNPray");

    let mut services_resolved = false;
    for _n in 0..999{
        let result: zbus::Result<bool> = bluetooth_proxy.get_property("ServicesResolved").await;
        if result.is_ok_and(|a| a){
            services_resolved = true;
            break;
        }
        sleep(Duration::from_millis(500)).await;
    }
    if !services_resolved{
        println!("Failed to find GATT attributes");
        return Err(zbus::Error::Failure("Failed to find GATT attributes".into()));
    }

    return Ok(device_path);
}

pub async fn new() -> Result<Self> {
    let connection:Connection = Connection::system().await?;
    
    
    
    //@todo Oh doing!!
    //Hardcoding hci0 cause if you are running into issues with hci0 then to bad
    let discovery_proxy:Proxy = Proxy::new(
        &connection,
        "org.bluez",
        "/org/bluez/hci0",
        "org.bluez.Adapter1",
    ).await?;

    // Clear any previous filters
    // Also Im killing the program if its failing cause im ganster like that
    let mut result: zbus::Result<()> = discovery_proxy.call("SetDiscoveryFilter", &HashMap::<&str, Variant>::new()).await;
    assert_eq!(result.is_ok(), true);
    println!("Cleared filter");


    // Start looking
    result = discovery_proxy.call("StartDiscovery", &()).await;
    assert_eq!(result.is_ok(), true);
    println!("Started discovery");

    let bluez_manager_proxy = ObjectManagerProxy::new(&connection, 
        "org.bluez", 
        "/").await?;

    let device_path = Self::get_connection(&connection, &bluez_manager_proxy).await?;

    let mut gatt_path: String = device_path.clone();
    gatt_path = gatt_path + GATT_PATH_END;
    println!("{:?}",gatt_path);
    let gatt_proxy:Proxy = Proxy::new(
        &connection,
        "org.bluez",
        gatt_path,
        "org.bluez.GattCharacteristic1",
    ).await?;



    
    // Sure discovery_proxy is not gatt_proxy but idk how to make a empty
    return Ok(Self{gatt_proxy })
}

//
//          The Commands
//

// I was gonna make a wrapper function for these but the commands are so random and varied its more work than its worth

// Changing color commands
pub async fn change_rbg(&self, r:u8, g:u8, b:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x7,0x5,0x3,r,g,b,0x10,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

pub async fn change_temp(&self, warmth:u8, coldness:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x6,0x5,0x2,warmth,coldness,0xFF,0x8,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

pub async fn change_single_color(&self, color:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x5,0x5,0x1,color,0xFF,0xFF,0x8,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

pub async fn change_brightness(&self, brightness:u8, lightmode:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x4,0x1,brightness,lightmode,0xFF, 0xFF,0x0,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

// Lasers
pub async fn change_laser(&self, laser:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x5,0x5,0x1,laser,0xFF,0xFF,0x1,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}
pub async fn change_laser_mode(&self, laser:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x5,0x3,laser,0xFF,0xFF, 0xFF,0x0,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}
pub async fn change_laser_speed(&self, laser_speed:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x4,0x2,laser_speed,0x4,0xFF, 0xFF,0xFF,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

// Mics

// Due to the function signiture eq_mode <128
pub async fn change_eq_mode(&self, eq_mode:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x5,0x3,eq_mode + 128,0x4,0xFF, 0xFF,0x0,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

// Values are 0 for off, 1 for on
pub async fn toggle_mic(&self, toggle:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x4,0x7,toggle,0x0,0xFF, 0xFF,0x0,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

pub async fn change_mic_sensitivity(&self, sensitivity:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x4,0x6,sensitivity,0xFF,0xFF, 0xFF,0x0,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}


// Misc

// To not top 8 bits are ignored for some reason, time in seconds
pub async fn change_countdown(&self, countdown:u32, timing_mode:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x7,0x76,(countdown & 255) as u8, ((countdown >> 8) & 255) as u8, ((countdown >> 16) & 255) as u8, timing_mode,0xFF,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

pub async fn change_mode(&self, mode:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x5,0x3,mode, 0x3,0xFF,0xFF,0x0,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

pub async fn change_mode_speed(&self, speed:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x4,0x2, speed, 0xFF,0xFF,0xFF,0x0,0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

pub async fn change_pin_seqence(&self, pin1:u8, pin2:u8, pin3:u8)->Result<()>{
    let command: Vec<u8> = vec![0x7E,0x6,0x81, pin1, pin2, pin3, 0xFF, 0x0, 0xEF];
    let mut value = HashMap::<&str, Variant>::new();
    value.insert("type", Variant::from("command"));
    self.gatt_proxy.call("WriteValue", &(command,value)).await
}

}