# Colors
These are commands based around the use of colors and actuall led operation


## Changing the brightnesss

### To execute
Send a byte packet
|  Index | Data |
|--------|-------|
| 0      |   0x7E  |
| 1      |  0x4  |
| 2      |   0x1  |
| 3      |   the brightnesss from 0x0-0xFF  |
| 4      |   the light mode this by default is 0xFF @todo  |
| 5      |   -0x1  |
| 6      |   -0x1  |
| 7      |   0x0    |
| 8      |   -0x17  |

<details>
<summary>The Code</summary>

```java
private void changeBrightness(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 4, 1, (byte) intent.getIntExtra(Extras.BLUETOOTHLE_BRIGHTNESS, 0), (byte) intent.getIntExtra(Extras.BLUETOOTHLE_LIGHT_MODE, 255), -1, -1, 0, -17};
            this.isSendDatas2 = true;
            Log.d("aaaaa", "打印当前发送的数据是" + Utils.bytes2hex(bArr));
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```

</details>

## Changing the color
### To execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0 |0x7E|
|1 |0x7|
|2 |0x5|
|3 |0x3|
|4 |R The values of rgb are any value from 0-255|
|5 |G|
|6 |B|
|7 |0x10|
|8 |-0x11|


<details>
<summary>The Code</summary>

```java
private void changeColor(Intent intent) {
        if (this.bluetoothAdapter != null) {
            int intExtra = intent.getIntExtra(Extras.BLUETOOTHLE_COLOR, 0);
            this.isSendDatas2 = true;
            sendCommand(new byte[]{126, 7, 5, 3, (byte) ((intExtra >> 16) & 255), (byte) ((intExtra >> 8) & 255), (byte) (intExtra & 255), 16, -17}, getAddressFromIntent(intent, true));
        }
    }
```

</details>

## Change Color Temperature
### To execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0 |0x7E|
|1 |0x6|
|2 |0x5|
|3 |0x2|
|4 |The warmth (default 0)|
|5 |The Coldness (default 0)|
|6 |-0x1|
|7 |0x8|
|8 |-0x11|

<details>
<summary>The Code</summary>

```java
private void changeColorTemperature(Intent intent) {
        if (this.bluetoothAdapter != null) {
            byte[] bArr = {126, 6, 5, 2, (byte) intent.getIntExtra(Extras.BLUETOOTHLE_COLOR_WARM, 0), (byte) intent.getIntExtra(Extras.BLUETOOTHLE_COLOR_COLD, 0), -1, 8, -17};
            this.isSendDatas2 = true;
            sendCommand(bArr, getAddressFromIntent(intent, true));
        }
    }
```

</details>

## Change to a single color
This appears to be a second command although the same as just setting the rgb command using change color.  
@todo figure out what the color actually sets  
### How to execute
Send a byte packet  
|  Index | Data |
|--------|-------|
|0|0x7E  |
|1|0x5 | 
|2|0x5 | 
|3|0x1|
|4|The single color | 
|5|-0x1  |
|6|-0x1|
|7|0x8  |
|8|-0x11  |

<details>
<summary>The Code</summary>

```java
private void changeSingleColor(Intent intent) {
        if (this.bluetoothAdapter != null) {
            sendCommand(new byte[]{126, 5, 5, 1, (byte) intent.getIntExtra(Extras.BLUETOOTHLE_SINGLE_COLOR, 0), -1, -1, 8, -17}, getAddressFromIntent(intent, true));
        }
    }
```

</details>  
    