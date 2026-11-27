# Misc
These are commands I couldnt fit anywhere else

## Change Count Down
@todo
This seems to change the time to countdown to but this is related to a family of timer functions im not certain about. What seems to be is the device and the controller sync times and then send a delta to the next operation. Im not very certain of this however
### To execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0 |0x7E|
|1 |0x7|
|2 |0x76|
|3 |16-23 bits of time till in seconds|
|4 |8-15 bits|
|5 |0-7 bits|
|6 |the timing mode, uncertain of the value but 1 and 0 are valid |
|7 |-0x1|
|8 |-0x11|

<details>
<summary>The Code</summary>

```java
private void changeCountDown(Intent intent) {
        if (this.bluetoothAdapter != null) {
            int intExtra = intent.getIntExtra(Extras.BLUETOOTHLE_TIMING_HOUR_MINUTE_SECOND, 0);
            int intExtra2 = intent.getIntExtra(Extras.BLUETOOTHLE_TIMING_WEEKS, 0);
            int intExtra3 = intent.getIntExtra(Extras.BLUETOOTHLE_TIMING_MODE, 0);
            int timeStamp = Utils.getTimeStamp((intExtra >> 16) & 255, (intExtra >> 8) & 255, intExtra2);
            this.isSendDatas1 = true;
            sendCommand(new byte[]{126, 7, 118, (byte) (timeStamp & 255), (byte) ((timeStamp >> 8) & 255), (byte) ((timeStamp >> 16) & 255), (byte) intExtra3, -1, -17}, getAddressFromIntent(intent, true));
        }
    }
```

</details>  
    


</details>  
    

    
## Changes the mode 
@todo no clue what this does
This probably has to do with the diffrent modes in the app
### To execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0|0x7E|
|1|0x5|
|2|0x3|
|3|the LE mode (default 0) + 128|
|4|0x3|
|5|-0x1|
|6|-0x1|
|7|0x0|
|8|-0x11|

<details>
<summary>The Code</summary>

```java
private void changeMode(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 5, 3, (byte) (intent.getIntExtra(Extras.BLUETOOTHLE_MODE, 0) + 128), 3, -1, -1, 0, -17};
            this.isSendDatas1 = true;
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```

</details>  
    
## Changes mode speed 
This changes the period that a certain animation or mode takes, no clue what the values are programaticly
### To execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0|0x7E|
|1|0x4|
|2|0x2|
|3|the LE mode speed(default 0)|
|4|-0x1|
|5|-0x1|
|6|-0x1|
|7|0x0|
|8|-0x11|

<details>
<summary>The Code</summary>

```java
private void changeModeSpeed(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 4, 2, (byte) intent.getIntExtra(Extras.BLUETOOTHLE_MODE_CHANGE_SPEED, 0), -1, -1, -1, 0, -17};
            this.isSendDatas2 = true;
            Log.d("aaaaa", "打印当前发送的数据是" + Utils.bytes2hex(bArr));
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```

</details>      

## Changes pin squence
Current understanding is that the values are sent based on thier position based right to left where R=1, B=2,G=3
@todo testing
### To execute
Send a byte packet 
|  Index | Data |
|--------|-------| 
|0|0x7E|
|1|0x6|
|2|-0x7F|
|3|Pin sequence 1|
|4|Pin sequence 2|
|5|Pin sequence 3|
|6|-0x1|
|7|0x0|
|8|-0x11|

<details>
<summary>The Code</summary>

```java
private void changePinSequence(Intent intent) {
        if (this.bluetoothAdapter != null) {
            int intExtra = intent.getIntExtra(Extras.BLUETOOTHLE_RGB_PIN_SEQUENCE, 66051);
            this.isSendDatas1 = true;
            sendCommand(new byte[]{126, 6, -127, (byte) ((intExtra >> 16) & 255), (byte) ((intExtra >> 8) & 255), (byte) (intExtra & 255), -1, 0, -17}, getAddressFromIntent(intent, true));
        }
    }
```

</details>      
    
</details>      

## Changes RGBW status

@todo I have no clue exactly what this does, It semms to toggle 3 pins but then also its not a definite toggle as -1 is a valid value for a pin. It also looks like it somtimes changes the status and then immedilty overwrites the values but I cannot figure out why this is remotly usefull. 

<details>
<summary>The Code</summary>

```java
private void changeRGBWStatus(Intent intent) {
        if (this.bluetoothAdapter != null) {
            int intExtra = intent.getIntExtra(Extras.BLUETOOTHLE_RGBW_ON, 255);
            int i5 = 0;
            int i6 = ((intExtra >> 16) & 1) == 1 ? 1 : 0;
            int i7 = (intExtra & 1) == 1 ? 1 : 0;
            int i8 = ((intExtra >> 8) & 1) == 1 ? 1 : 0;
            int i9 = i6 != 0 ? 224 : 0;
            if (i7 != 0) {
                i9 |= 16;
            }
            int intExtra2 = intent.getIntExtra(Extras.BLUETOOTHLE_LIGHT_MODE, 0);
            if (intExtra2 == 0 || intExtra2 == 1) {
                i5 = i6;
            } else if (intExtra2 == 2) {
                i5 = i7;
            } else if (intExtra2 == 3 || intExtra2 == 4) {
                i5 = i8;
            }
            List<String> addressFromIntent = getAddressFromIntent(intent, true);
            List<DeviceBean> recentDeviceSnapshot = CommonControl.getInstance().getRecentDeviceSnapshot();
            ArrayList arrayList = new ArrayList();
            ArrayList arrayList2 = new ArrayList();
            for (String str : addressFromIntent) {
                DeviceBean deviceBean = (DeviceBean) Utils.getObjectByAddress(recentDeviceSnapshot, str);
                String deviceName = deviceBean != null ? deviceBean.getDeviceName() : "";
                if (deviceName != null && deviceName.contains("INTRO") && i5 == 1) {
                    arrayList2.add(str);
                } else {
                    arrayList.add(str);
                }
            }
            this.isSendDatas1 = true;
            if (!arrayList.isEmpty()) {
                byte[] bArrBuildRGBWPacket = buildRGBWPacket((byte) i9, (byte) intExtra2, (byte) i5);
                Log.d("aaaaa", "打印发送的数据" + HexUtil.bytesToHexString(bArrBuildRGBWPacket));
                sendCommand(bArrBuildRGBWPacket, arrayList);
            }
            if (arrayList2.isEmpty()) {
                return;
            }
            byte[] bArrBuildRGBWPacket2 = buildRGBWPacket((byte) -1, (byte) intExtra2, (byte) i5);
            Log.d("aaaaa", "打印发送的数据(INTRO)" + HexUtil.bytesToHexString(bArrBuildRGBWPacket2));
            sendCommand(bArrBuildRGBWPacket2, arrayList2);
        }
    }
```

</details>     
    