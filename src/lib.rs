use embedded_hal::digital::OutputPin;

pub struct Led<P> {
    pin: P,
    is_on: bool,
}

impl<P: OutputPin> Led<P> {
    // Initialise LED in OFF state
    pub fn new(mut pin: P) -> Result<Self, P::Error> {
        pin.set_low()?;

        Ok(Self { pin, is_on: false })
    }

    // Initialise LED in ON state
    pub fn new_on(mut pin: P) -> Result<Self, P::Error> {
        pin.set_high()?;
        Ok(Self { pin, is_on: true })
    }

    // Turn the LED to ON
    pub fn on(&mut self) -> Result<(), P::Error> {
        self.pin.set_high()?;
        self.is_on = true;
        Ok(())
    }

    // Turn the LED to OFF
    pub fn off(&mut self) -> Result<(), P::Error> {
        self.pin.set_low()?;
        self.is_on = false;
        Ok(())
    }

    // Toggle LED state
    pub fn toggle(&mut self) -> Result<(), P::Error> {
        if self.is_on { self.off() } else { self.on() }
    }

    pub fn is_on(&self) -> bool {
        self.is_on
    }
}

#[cfg(test)]
mod tests {
    use {
        super::*,
        embedded_hal_mock::eh1::digital::{
            Mock as PinMock, State as PinState, Transaction as PinTransaction,
        },
    };

    #[test]
    fn led_turns_off_correctly() {
        let expectations = [
            PinTransaction::set(PinState::High),
            PinTransaction::set(PinState::Low),
        ];

        let pin = PinMock::new(&expectations);
        let mut pin_clone = pin.clone();

        let mut led = Led::new_on(pin).unwrap();
        assert_eq!(led.is_on(), true);

        led.off().unwrap();
        assert_eq!(led.is_on(), false);

        pin_clone.done();
    }

    #[test]
    fn led_turns_on_correctly() {
        let expectations = [
            PinTransaction::set(PinState::Low),
            PinTransaction::set(PinState::High),
        ];

        let pin = PinMock::new(&expectations);
        let mut pin_clone = pin.clone();

        let mut led = Led::new(pin).unwrap();
        assert_eq!(led.is_on(), false);

        led.on().unwrap();
        assert_eq!(led.is_on(), true);

        pin_clone.done();
    }

    #[test]
    fn led_toggles_correctly() {
        let expectations = [
            PinTransaction::set(PinState::Low),
            PinTransaction::set(PinState::High),
            PinTransaction::set(PinState::Low),
            PinTransaction::set(PinState::High),
        ];

        let pin = PinMock::new(&expectations);
        // Keep a copy to verify all expected operations happened.
        let mut pin_clone = pin.clone();

        let mut led = Led::new(pin).unwrap();
        assert_eq!(led.is_on(), false);

        led.toggle().unwrap();
        assert_eq!(led.is_on(), true);

        led.toggle().unwrap();
        assert_eq!(led.is_on(), false);

        led.toggle().unwrap();
        assert_eq!(led.is_on(), true);

        pin_clone.done();
    }
}
