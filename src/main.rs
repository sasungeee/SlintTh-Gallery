slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    Gallery::new()?.run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::platform::{software_renderer::MinimalSoftwareWindow, Platform, WindowAdapter};
    use std::{fs, rc::Rc};

    struct Display(Rc<MinimalSoftwareWindow>);

    impl Platform for Display {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }

    #[test]
    fn compiled_gallery_renders_configured_surface_and_button() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("SlintTh")).unwrap();
        fs::write(
            dir.path().join("SlintTh/config.toml"),
            r##"
mode = "light"
[light.global]
background = "#193142"
animations = false
[widgets.TabWidget]
tab-detached = true
tab-inset-x = 2
tab-inset-y = 2
selected-radius = 14
inactive-radius = 0
tab-divider-width = 0
tab-baseline-width = 0
inactive-background = "#42628b"
layer-on-mica-base-alt = "#b76726"
layer-on-mica-base-alt-secondary = "#579b6a"
[widgets.Switch]
text-secondary = "#1368af"
[widgets.Switch.disabled]
text-secondary = "#acacac"
[widgets.Switch.pressed]
state-thumb-background = "#fd3535"
[widgets.Switch.hover]
text-secondary = "#face81"
[widgets.Slider]
accent-background = "#31c549"
[widgets.Slider.pressed]
state-thumb-inner-background = "#1852a7"
[widgets.Slider.hover]
secondary-accent-background = "#ab3729"
thumb-hover-growth = 0
[widgets.Button]
accent-background = "#ce1963"
"##,
        )
        .unwrap();
        std::env::set_var("XDG_CONFIG_HOME", dir.path());
        let window = MinimalSoftwareWindow::new(Default::default());
        slint::platform::set_platform(Box::new(Display(window.clone()))).unwrap();
        let gallery = Gallery::new().unwrap();
        gallery.show().unwrap();
        window.set_size(slint::PhysicalSize::new(760, 540));
        let mut pixels = vec![slint::Rgb8Pixel::default(); 760 * 540];
        assert!(window.draw_if_needed(|r| {
            r.render(&mut pixels, 760);
        }));
        for (r, g, b) in [(0x19, 0x31, 0x42), (0xce, 0x19, 0x63)] {
            assert!(
                pixels
                    .iter()
                    .filter(|p| (p.r, p.g, p.b) == (r, g, b))
                    .count()
                    > 100
            );
        }

        // The menu bar may be native or rendered above the tabs.
        let selected = (0xb7, 0x67, 0x26);
        let tab_top = pixels
            .chunks_exact(760)
            .position(|row| {
                let p = row[120];
                (p.r, p.g, p.b) == selected
            })
            .expect("selected tab missing")
            - 3; // Two pixels of inset and one pixel of border.

        // Sample blank space in each tab header, away from the title and border.
        let tab_colors = |frame: &[slint::Rgb8Pixel]| {
            [140, 325, 500, 710].map(|x| {
                let p = frame[(tab_top + 14) * 760 + x];
                (p.r, p.g, p.b)
            })
        };
        let inactive = (0x42, 0x62, 0x8b);
        let hovered = (0x57, 0x9b, 0x6a);
        assert_eq!(
            tab_colors(&pixels),
            [selected, inactive, inactive, inactive]
        );
        // With a closed contour the selected tab cuts away both left corners.
        // Switching pages leaves the same points inside the square inactive tab.
        let left_edge = |frame: &[slint::Rgb8Pixel]| {
            [(3, 4), (10, 16), (3, 27)].map(|(x, y)| {
                let p = frame[(tab_top + y) * 760 + x];
                (p.r, p.g, p.b)
            })
        };
        let surface = (0x19, 0x31, 0x42);
        assert_eq!(left_edge(&pixels), [surface, selected, surface]);
        let position = slint::LogicalPosition::new(325., (tab_top + 14) as f32);
        gallery
            .window()
            .dispatch_event(slint::platform::WindowEvent::PointerMoved { position });
        assert!(window.draw_if_needed(|r| {
            r.render(&mut pixels, 760);
        }));
        assert_eq!(tab_colors(&pixels), [selected, hovered, inactive, inactive]);
        gallery.set_page(1);
        assert!(window.draw_if_needed(|r| {
            r.render(&mut pixels, 760);
        }));
        assert_eq!(
            tab_colors(&pixels),
            [inactive, selected, inactive, inactive]
        );
        assert_eq!(left_edge(&pixels), [inactive; 3]);
        gallery.set_page(0);
        assert!(window.draw_if_needed(|r| {
            r.render(&mut pixels, 760);
        }));

        // Different hover colors prove the pointer actually entered each control.
        // The slider track shares the idle thumb color, but is thinner than the thumb.
        let bounds = |frame: &[slint::Rgb8Pixel], rgb| {
            let mut points = frame
                .iter()
                .enumerate()
                .filter(|(_, p)| (p.r, p.g, p.b) == rgb);
            let (first, _) = points
                .next()
                .expect("thumb color missing from rendered frame");
            points.fold(
                (first % 760, first / 760, first / 760),
                |(right, top, bottom), (i, _)| {
                    (right.max(i % 760), top.min(i / 760), bottom.max(i / 760))
                },
            )
        };
        for (idle, hover, pressed) in [
            ((0x13, 0x68, 0xaf), (0xfa, 0xce, 0x81), (0xfd, 0x35, 0x35)),
            ((0x31, 0xc5, 0x49), (0xab, 0x37, 0x29), (0x18, 0x52, 0xa7)),
        ] {
            let (right, top, bottom) = bounds(&pixels, idle);
            let position =
                slint::LogicalPosition::new((right - 4) as f32, ((top + bottom) / 2) as f32);
            gallery
                .window()
                .dispatch_event(slint::platform::WindowEvent::PointerMoved { position });
            assert!(window.draw_if_needed(|r| {
                r.render(&mut pixels, 760);
            }));
            let bounds_before_press = bounds(&pixels, hover);
            let (_, hover_top, hover_bottom) = bounds_before_press;
            assert_eq!((hover_top, hover_bottom), (top, bottom));
            let button = slint::platform::PointerEventButton::Left;
            gallery
                .window()
                .dispatch_event(slint::platform::WindowEvent::PointerPressed { position, button });
            assert!(window.draw_if_needed(|r| {
                r.render(&mut pixels, 760);
            }));
            assert_eq!(bounds(&pixels, pressed), bounds_before_press);
            gallery
                .window()
                .dispatch_event(slint::platform::WindowEvent::PointerReleased { position, button });
        }
        let mut previous = pixels.clone();
        for page in [1, 2, 3] {
            gallery.set_page(page);
            assert!(window.draw_if_needed(|r| {
                r.render(&mut pixels, 760);
            }));
            assert!(pixels.iter().zip(&previous).filter(|(a, b)| a != b).count() > 1000);
            previous.clone_from(&pixels);
        }
    }
}
