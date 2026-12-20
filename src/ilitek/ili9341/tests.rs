//! Exercise the CYD's four-wire framing through both the SPI bus and GPIO.

use super::*;
use rsemu_bus::spi::{Mode, pin as spi_pin};
use rsemu_core::device::{Device, SinkPin};
use rsemu_core::props::Value;
use rsemu_core::state::{MachineShape, Migrations, StateReader, StateWriter};
use rsemu_core::wire::{Level, WireId};

fn drive(pin: &SinkPin, level: Level) {
    pin.sink.set_level(WireId::new(1), pin.line, level);
}

/// One transaction. Read replies remain live until CSX rises.
fn send(dev: &Ili9341, command: u8, params: &[u8]) {
    let dc = dev.sink(pin::DC, &[]).unwrap();
    let spi = dev.spi_slave();
    spi.select(true);
    drive(&dc, Level::Low);
    spi.transfer(u32::from(command));
    drive(&dc, Level::High);
    for &byte in params {
        spi.transfer(u32::from(byte));
    }
    spi.select(false);
}

fn read<const N: usize>(dev: &Ili9341, command: u8) -> [u8; N] {
    let dc = dev.sink(pin::DC, &[]).unwrap();
    let spi = dev.spi_slave();
    spi.select(true);
    drive(&dc, Level::Low);
    spi.transfer(u32::from(command));
    drive(&dc, Level::High);
    let result = core::array::from_fn(|_| {
        let before = spi.peek();
        assert_eq!(spi.transfer(0), before);
        before as u8
    });
    spi.select(false);
    assert_eq!(spi.peek(), 0xff);
    result
}

fn seen(dev: &Ili9341, x: usize, y: u32) -> [u8; 3] {
    let mut row = [[0; 3]; WIDTH as usize];
    dev.panel().read_row(y, &mut row);
    row[x]
}

fn restore(dev: &Ili9341) -> Ili9341 {
    let class = dev.class();
    let mut shape = MachineShape::new();
    shape.add_device("tft", class.name).unwrap();
    let mut w = StateWriter::new(shape);
    {
        let mut chunk = w.chunk("tft", class.name, class.version).unwrap();
        dev.save(&mut chunk).unwrap();
    }
    let bytes = w.to_vec().unwrap();
    let reader = StateReader::new(&bytes).unwrap();
    let chunk = reader
        .load("tft", class.name, class.version, &Migrations::new())
        .unwrap();
    let other = Ili9341::new(&Props::new()).unwrap();
    other.load(&mut chunk.reader()).unwrap();
    other
}

#[test]
fn the_panel_is_a_distinct_spi4_class_with_240_by_320_gram() {
    let panel = crate::lcd::panel_display::capture::classes()
        .into_iter()
        .find(|p| p.name == "ilitek.ili9341")
        .unwrap();
    let built = (panel.construct)(&Props::new()).unwrap();
    assert_eq!(built.instance.class().name, "ilitek.ili9341");
    assert_eq!(built.panel.geometry(), (240, 320));
    let dev = Ili9341::new(&Props::new()).unwrap();
    assert_eq!(dev.interface(), Interface::Spi4);
    assert_eq!(dev.spi_slave().format().bits, 8);
    assert_eq!(dev.spi_slave().format().mode, Mode::Mode0);
    assert_eq!(dev.registers().column, (0, 239));
    assert_eq!(dev.registers().page, (0, 319));
    assert_eq!(dev.memory_pixel(239, 319), Some([0; 3]));
    assert_eq!(dev.memory_pixel(240, 0), None);
    assert_eq!(dev.memory_pixel(0, 320), None);
    for (key, value) in [
        ("interface", Value::from("spi3")),
        ("id", Value::from(0x1000000u64)),
        ("variant", Value::from("ili9486")),
    ] {
        let mut props = Props::new();
        props.insert(key, value);
        assert!(Ili9341::new(&props).is_err(), "{key}");
    }
}

#[test]
fn four_wire_window_wrap_orientation_and_inversion_match_the_gram() {
    let mut props = Props::new();
    props.insert("filter", Value::from("bgr"));
    let dev = Ili9341::new(&props).unwrap();
    send(&dev, SLPOUT, &[]);
    send(&dev, 0xe0, &[0x55; 15]); // panel gamma
    send(&dev, MADCTL, &[MADCTL_MV | MADCTL_MX | MADCTL_BGR]);
    send(&dev, COLMOD, &[0x55]);
    send(&dev, CASET, &[1, 0x3e, 1, 0x3f]);
    send(&dev, PASET, &[0, 0xef, 0, 0xef]);
    send(&dev, RAMWR, &[0xf8, 0x00, 0x07, 0xe0]);
    assert_eq!(seen(&dev, 0, 318), [0; 3]);
    send(&dev, DISPON, &[]);
    assert_eq!(seen(&dev, 0, 318), [255, 0, 0]);
    assert_eq!(seen(&dev, 0, 319), [0, 255, 0]);
    send(&dev, RAMWRC, &[0x00, 0x1f]);
    assert_eq!(seen(&dev, 0, 318), [0, 0, 255]);
    send(&dev, INVON, &[]);
    assert_eq!(seen(&dev, 0, 318), [255, 255, 0]);
    assert_eq!(read(&dev, RAMRD), [0, 0, 0, 0xfc, 0, 0xfc, 0]);
    send(&dev, INVOFF, &[]);
    assert_eq!(seen(&dev, 0, 318), [0, 0, 255]);
    assert_eq!(read(&dev, RDDPM), [0x9c]);
    send(&dev, SWRESET, &[]);
    assert_eq!(read(&dev, RDDPM), [0x08]);
    assert_eq!(read(&dev, RDDMADCTL), [0x68]);
    assert_eq!(read(&dev, RDDCOLMOD), [0x55]);
    drive(&dev.sink(pin::RES, &[]).unwrap(), Level::Low);
    assert_eq!(dev.registers().madctl, 0);
    assert_eq!(dev.registers().colmod, 6);
    assert_eq!(dev.memory_pixel(0, 318), Some([0, 0, 63]));
}

#[test]
fn module_id_and_status_start_after_one_clock_and_ic_code_after_one_byte() {
    // ILI9341 V1.11 §7.1.10, Figures on pp. 38–39. Ones are a released
    // MISO line before and after the response.
    let dev = Ili9341::new(&Props::new()).unwrap();
    assert_eq!(read(&dev, RDDID), [0x80, 0x40, 0, 0x7f]);
    assert_eq!(read(&dev, RDDST), [0x80, 0x30, 0x80, 0, 0x7f]);
    assert_eq!(read(&dev, RDID4), [0, 0, 0x93, 0x41]);
    let mut props = Props::new();
    props.insert("id", Value::from(0x25a3cdu64));
    let dev = Ili9341::new(&props).unwrap();
    assert_eq!(read(&dev, RDID1), [0x25]);
    assert_eq!(read(&dev, RDID2), [0xa3]);
    assert_eq!(read(&dev, RDID3), [0xcd]);
    assert_eq!(read(&dev, RDDID), [0x92, 0xd1, 0xe6, 0xff]);
    assert_eq!(read(&dev, RDID4), [0, 0, 0x93, 0x41]);
}

#[test]
fn gpio_samples_dc_and_shifts_read_data_on_the_falling_edge() {
    let dev = Ili9341::new(&Props::new()).unwrap();
    let pin = |name| dev.sink(name, &[]).unwrap();
    let (dc, cs, mosi, sck) = (
        pin(pin::DC),
        pin(spi_pin::CS_NAME),
        pin(spi_pin::MOSI_NAME),
        pin(spi_pin::SCK_NAME),
    );
    let byte = |dc_level, value: u8| {
        drive(&dc, dc_level);
        let mut miso = 0;
        for i in (0..8).rev() {
            drive(&sck, Level::Low);
            drive(&mosi, Level::from_bool(value & (1 << i) != 0));
            miso = (miso << 1) | u8::from(dev.sda().as_bool());
            drive(&sck, Level::High);
        }
        miso
    };
    drive(&cs, Level::Low);
    byte(Level::Low, MADCTL);
    byte(Level::High, 0x28);
    byte(Level::Low, RDDMADCTL);
    assert_eq!(byte(Level::High, 0), 0x28);
    drive(&cs, Level::High);
    assert_eq!(dev.sda(), Level::High);
}

#[test]
fn snapshots_resume_a_partial_pixel_and_a_non_byte_aligned_reply() {
    let dev = Ili9341::new(&Props::new()).unwrap();
    send(&dev, RAMWR, &[0x07, 0x43]);
    let dev = restore(&dev);
    dev.spi_slave().select(true);
    dev.spi_slave().transfer(0x88);
    assert_eq!(dev.memory_pixel(0, 0), Some([1, 16, 34]));
    drive(&dev.sink(pin::DC, &[]).unwrap(), Level::Low);
    dev.spi_slave().transfer(u32::from(RDDID));
    assert_eq!(dev.spi_slave().transfer(0), 0x80);
    let dev = restore(&dev);
    let spi = dev.spi_slave();
    assert_eq!(spi.peek(), 0x40);
    assert_eq!(spi.transfer(0), 0x40);
    assert_eq!(spi.transfer(0), 0);
    assert_eq!(spi.transfer(0), 0x7f);
}

#[test]
fn interface_control_expands_the_two_five_bit_channels_per_ili9341() {
    // §8.3.28. Red 16 and blue 3 straddle the halfway point, and green
    // has the same top five bits as red, selecting G0 in mode 11.
    let dev = Ili9341::new(&Props::new()).unwrap();
    send(&dev, COLMOD, &[5]);
    for (mode, red, blue) in [(0, 33, 6), (1, 32, 6), (2, 33, 7), (3, 32, 7)] {
        send(&dev, IFCTL, &[1, mode << 4, 0]);
        send(&dev, RAMWR, &[0x84, 0x03, 0xff, 0xe0]);
        assert_eq!(dev.memory_pixel(0, 0), Some([red, 32, blue]));
        // The special cases in the 01 and 10 rows preserve the endpoints.
        assert_eq!(dev.memory_pixel(1, 0), Some([63, 63, 0]));
    }
}
