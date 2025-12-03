//! Core types for VSTGUI integration.
//!
//! This module provides idiomatic Rust wrappers around VSTGUI's basic types like rectangles,
//! colors, and points. These types handle conversions to and from the FFI layer.

use crate::ffi;

/// A rectangle in VSTGUI's coordinate system.
///
/// Rectangles are defined by their left, top, right, and bottom coordinates.
/// The coordinate system has the origin at the top-left corner, with x increasing
/// to the right and y increasing downward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// The left edge of the rectangle
    pub left: f64,
    /// The top edge of the rectangle
    pub top: f64,
    /// The right edge of the rectangle
    pub right: f64,
    /// The bottom edge of the rectangle
    pub bottom: f64,
}

impl Rect {
    /// Creates a new rectangle with the given coordinates.
    ///
    /// # Examples
    ///
    /// ```
    /// use nih_plug_vstgui::Rect;
    ///
    /// let rect = Rect::new(10.0, 20.0, 110.0, 120.0);
    /// assert_eq!(rect.left, 10.0);
    /// assert_eq!(rect.top, 20.0);
    /// assert_eq!(rect.right, 110.0);
    /// assert_eq!(rect.bottom, 120.0);
    /// ```
    pub fn new(left: f64, top: f64, right: f64, bottom: f64) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// Creates a new rectangle from a width and height, positioned at the origin.
    ///
    /// # Examples
    ///
    /// ```
    /// use nih_plug_vstgui::Rect;
    ///
    /// let rect = Rect::from_size(100.0, 200.0);
    /// assert_eq!(rect.left, 0.0);
    /// assert_eq!(rect.top, 0.0);
    /// assert_eq!(rect.right, 100.0);
    /// assert_eq!(rect.bottom, 200.0);
    /// ```
    pub fn from_size(width: f64, height: f64) -> Self {
        Self {
            left: 0.0,
            top: 0.0,
            right: width,
            bottom: height,
        }
    }

    /// Returns the width of the rectangle.
    ///
    /// # Examples
    ///
    /// ```
    /// use nih_plug_vstgui::Rect;
    ///
    /// let rect = Rect::new(10.0, 20.0, 110.0, 120.0);
    /// assert_eq!(rect.width(), 100.0);
    /// ```
    pub fn width(&self) -> f64 {
        self.right - self.left
    }

    /// Returns the height of the rectangle.
    ///
    /// # Examples
    ///
    /// ```
    /// use nih_plug_vstgui::Rect;
    ///
    /// let rect = Rect::new(10.0, 20.0, 110.0, 120.0);
    /// assert_eq!(rect.height(), 100.0);
    /// ```
    pub fn height(&self) -> f64 {
        self.bottom - self.top
    }
}

impl From<Rect> for ffi::Rect {
    fn from(rect: Rect) -> Self {
        ffi::Rect {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        }
    }
}

impl From<ffi::Rect> for Rect {
    fn from(rect: ffi::Rect) -> Self {
        Rect {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        }
    }
}

/// A color in RGBA format.
///
/// Colors are represented with 8-bit components for red, green, blue, and alpha channels.
/// Alpha of 255 is fully opaque, 0 is fully transparent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// Red component (0-255)
    pub red: u8,
    /// Green component (0-255)
    pub green: u8,
    /// Blue component (0-255)
    pub blue: u8,
    /// Alpha component (0-255, where 255 is fully opaque)
    pub alpha: u8,
}

impl Color {
    /// Creates a new color with the given RGBA components.
    ///
    /// # Examples
    ///
    /// ```
    /// use nih_plug_vstgui::Color;
    ///
    /// let color = Color::new(255, 128, 64, 200);
    /// assert_eq!(color.red, 255);
    /// assert_eq!(color.green, 128);
    /// assert_eq!(color.blue, 64);
    /// assert_eq!(color.alpha, 200);
    /// ```
    pub fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }

    /// Creates a new opaque color with the given RGB components.
    ///
    /// The alpha channel is set to 255 (fully opaque).
    ///
    /// # Examples
    ///
    /// ```
    /// use nih_plug_vstgui::Color;
    ///
    /// let color = Color::rgb(100, 150, 200);
    /// assert_eq!(color.red, 100);
    /// assert_eq!(color.green, 150);
    /// assert_eq!(color.blue, 200);
    /// assert_eq!(color.alpha, 255);
    /// ```
    pub fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self::new(red, green, blue, 255)
    }
}

impl From<Color> for ffi::Color {
    fn from(color: Color) -> Self {
        ffi::Color {
            red: color.red,
            green: color.green,
            blue: color.blue,
            alpha: color.alpha,
        }
    }
}

impl From<ffi::Color> for Color {
    fn from(color: ffi::Color) -> Self {
        Color {
            red: color.red,
            green: color.green,
            blue: color.blue,
            alpha: color.alpha,
        }
    }
}

/// A 2D point in VSTGUI's coordinate system.
///
/// Points use the same coordinate system as rectangles, with the origin at the top-left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// The x coordinate
    pub x: f64,
    /// The y coordinate
    pub y: f64,
}

impl Point {
    /// Creates a new point with the given coordinates.
    ///
    /// # Examples
    ///
    /// ```
    /// use nih_plug_vstgui::Point;
    ///
    /// let point = Point::new(42.0, 84.0);
    /// assert_eq!(point.x, 42.0);
    /// assert_eq!(point.y, 84.0);
    /// ```
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl From<Point> for ffi::Point {
    fn from(point: Point) -> Self {
        ffi::Point {
            x: point.x,
            y: point.y,
        }
    }
}

impl From<ffi::Point> for Point {
    fn from(point: ffi::Point) -> Self {
        Point {
            x: point.x,
            y: point.y,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rect_new() {
        let rect = Rect::new(10.0, 20.0, 110.0, 120.0);
        assert_eq!(rect.left, 10.0);
        assert_eq!(rect.top, 20.0);
        assert_eq!(rect.right, 110.0);
        assert_eq!(rect.bottom, 120.0);
    }

    #[test]
    fn test_rect_from_size() {
        let rect = Rect::from_size(100.0, 200.0);
        assert_eq!(rect.left, 0.0);
        assert_eq!(rect.top, 0.0);
        assert_eq!(rect.right, 100.0);
        assert_eq!(rect.bottom, 200.0);
    }

    #[test]
    fn test_rect_width_height() {
        let rect = Rect::new(10.0, 20.0, 110.0, 120.0);
        assert_eq!(rect.width(), 100.0);
        assert_eq!(rect.height(), 100.0);
    }

    #[test]
    fn test_rect_to_ffi() {
        let rect = Rect::new(10.0, 20.0, 110.0, 120.0);
        let ffi_rect: ffi::Rect = rect.into();
        assert_eq!(ffi_rect.left, 10.0);
        assert_eq!(ffi_rect.top, 20.0);
        assert_eq!(ffi_rect.right, 110.0);
        assert_eq!(ffi_rect.bottom, 120.0);
    }

    #[test]
    fn test_rect_from_ffi() {
        let ffi_rect = ffi::Rect {
            left: 10.0,
            top: 20.0,
            right: 110.0,
            bottom: 120.0,
        };
        let rect: Rect = ffi_rect.into();
        assert_eq!(rect.left, 10.0);
        assert_eq!(rect.top, 20.0);
        assert_eq!(rect.right, 110.0);
        assert_eq!(rect.bottom, 120.0);
    }

    #[test]
    fn test_rect_round_trip() {
        let original = Rect::new(10.0, 20.0, 110.0, 120.0);
        let ffi_rect: ffi::Rect = original.into();
        let result: Rect = ffi_rect.into();
        assert_eq!(original, result);
    }

    #[test]
    fn test_color_new() {
        let color = Color::new(255, 128, 64, 200);
        assert_eq!(color.red, 255);
        assert_eq!(color.green, 128);
        assert_eq!(color.blue, 64);
        assert_eq!(color.alpha, 200);
    }

    #[test]
    fn test_color_rgb() {
        let color = Color::rgb(100, 150, 200);
        assert_eq!(color.red, 100);
        assert_eq!(color.green, 150);
        assert_eq!(color.blue, 200);
        assert_eq!(color.alpha, 255);
    }

    #[test]
    fn test_color_to_ffi() {
        let color = Color::new(255, 128, 64, 200);
        let ffi_color: ffi::Color = color.into();
        assert_eq!(ffi_color.red, 255);
        assert_eq!(ffi_color.green, 128);
        assert_eq!(ffi_color.blue, 64);
        assert_eq!(ffi_color.alpha, 200);
    }

    #[test]
    fn test_color_from_ffi() {
        let ffi_color = ffi::Color {
            red: 255,
            green: 128,
            blue: 64,
            alpha: 200,
        };
        let color: Color = ffi_color.into();
        assert_eq!(color.red, 255);
        assert_eq!(color.green, 128);
        assert_eq!(color.blue, 64);
        assert_eq!(color.alpha, 200);
    }

    #[test]
    fn test_color_round_trip() {
        let original = Color::new(255, 128, 64, 200);
        let ffi_color: ffi::Color = original.into();
        let result: Color = ffi_color.into();
        assert_eq!(original, result);
    }

    #[test]
    fn test_point_new() {
        let point = Point::new(42.0, 84.0);
        assert_eq!(point.x, 42.0);
        assert_eq!(point.y, 84.0);
    }

    #[test]
    fn test_point_to_ffi() {
        let point = Point::new(42.0, 84.0);
        let ffi_point: ffi::Point = point.into();
        assert_eq!(ffi_point.x, 42.0);
        assert_eq!(ffi_point.y, 84.0);
    }

    #[test]
    fn test_point_from_ffi() {
        let ffi_point = ffi::Point { x: 42.0, y: 84.0 };
        let point: Point = ffi_point.into();
        assert_eq!(point.x, 42.0);
        assert_eq!(point.y, 84.0);
    }

    #[test]
    fn test_point_round_trip() {
        let original = Point::new(42.0, 84.0);
        let ffi_point: ffi::Point = original.into();
        let result: Point = ffi_point.into();
        assert_eq!(original, result);
    }
}
