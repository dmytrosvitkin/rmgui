use crate::{Position, Size, Title, WindowFullscreenSetting, WindowGeometry, WindowIcons, WindowPosition, WindowSize, window::{WindowDecorationSetting, WindowTitle, WindowVisibilitySetting}};

#[derive(Clone)]
pub struct WindowConfig{
    pub(super)window_title:WindowTitle,
    pub(super)window_icons:WindowIcons,

    pub(super)window_geometry:WindowGeometry,
    
    pub(super)window_visibility_setting:WindowVisibilitySetting,
    pub(super)window_decoration_setting:WindowDecorationSetting,
    pub(super)window_fullscreen_setting:WindowFullscreenSetting
}

impl WindowConfig{
    pub const fn new(
        window_title:WindowTitle,
        window_icons:WindowIcons,

        window_geometry:WindowGeometry,
    
        window_visibility_setting:WindowVisibilitySetting,
        window_decoration_setting:WindowDecorationSetting,
        window_fullscreen_setting:WindowFullscreenSetting
    )
    ->Self{
        Self{
            window_title,
            window_icons,

            window_geometry,
            
            window_visibility_setting,
            window_decoration_setting,
            window_fullscreen_setting
        }
    }

    pub fn new_default()->Self{
        Self::new(
            WindowTitle::new(
                Title::from_str("New Application Window")
            ),
            WindowIcons::new(
                None,
                    None
            ),

            WindowGeometry::new(
                WindowSize::new(
                    Size::new(800,600),
                    Size::new_min(),
                    Size::new_max(),
                    Size::new(true,true)
                ),
                WindowPosition::new(
                    Position::new(0,0)
                )
            ),

            WindowVisibilitySetting::new(
                false,
                false,
                true,
                true
            ),
            WindowDecorationSetting::new_default(),
            WindowFullscreenSetting::new(
                false,
                false,
                super::WindowFullscreenMode::None
            )
        )
    }
}