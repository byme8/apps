use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::OwnedFd;

use alacritty_terminal::event::WindowSize;
use alacritty_terminal::grid::Dimensions;
use rustix_openpty::openpty;
use rustix_openpty::rustix::io::ioctl_fionbio;
use rustix_openpty::rustix::termios::{
    InputModes, OptionalActions, Winsize, tcgetattr, tcsetattr, tcsetwinsize,
};

const LEAST_COLS: u16 = 2;
const LEAST_ROWS: u16 = 1;
const MOST: u16 = 1000;
const CELL_WIDTH: u16 = 8;
const CELL_HEIGHT: u16 = 18;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    pub cols: u16,
    pub rows: u16,
}

impl Size {
    pub const FIRST: Self = Self { cols: 80, rows: 24 };

    pub fn new(cols: u16, rows: u16) -> Self {
        Self {
            cols: cols.clamp(LEAST_COLS, MOST),
            rows: rows.clamp(LEAST_ROWS, MOST),
        }
    }

    pub fn window(self) -> WindowSize {
        WindowSize {
            num_lines: self.rows,
            num_cols: self.cols,
            cell_width: CELL_WIDTH,
            cell_height: CELL_HEIGHT,
        }
    }

    pub fn less_a_row(self) -> Self {
        Self::new(self.cols, self.rows - 1)
    }

    fn of_pty(self) -> Winsize {
        Winsize {
            ws_row: self.rows,
            ws_col: self.cols,
            ws_xpixel: self.cols * CELL_WIDTH,
            ws_ypixel: self.rows * CELL_HEIGHT,
        }
    }
}

impl Dimensions for Size {
    fn total_lines(&self) -> usize {
        self.screen_lines()
    }

    fn screen_lines(&self) -> usize {
        self.rows.into()
    }

    fn columns(&self) -> usize {
        self.cols.into()
    }
}

pub struct Pty(File);

impl Pty {
    pub fn open(size: Size) -> io::Result<(Self, OwnedFd)> {
        let pty = openpty(None, Some(&size.of_pty()))?;
        let mut modes = tcgetattr(&pty.controller)?;
        modes.input_modes.set(InputModes::IUTF8, true);
        tcsetattr(&pty.controller, OptionalActions::Now, &modes)?;
        ioctl_fionbio(&pty.controller, true)?;
        Ok((Self(File::from(pty.controller)), pty.user))
    }

    pub fn file(&self) -> &File {
        &self.0
    }

    pub fn resize(&self, size: Size) {
        let _ = tcsetwinsize(&self.0, size.of_pty());
    }

    pub fn read(&self, into: &mut [u8]) -> io::Result<usize> {
        (&self.0).read(into)
    }

    pub fn write(&self, bytes: &[u8]) -> io::Result<usize> {
        (&self.0).write(bytes)
    }
}
