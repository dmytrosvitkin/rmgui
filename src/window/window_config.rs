use crate::{Position, Size, Title, WindowFullscreenSetting, WindowGeometry, WindowIcons, WindowPosition, WindowSize, window::{WindowDecorationSetting, WindowTitle, WindowVisibilitySetting}};

#[derive(Clone)]
pub struct WindowConfig{
    window_title:WindowTitle,
    window_icons:WindowIcons,

    window_geometry:WindowGeometry,
    
    window_visibility_setting:WindowVisibilitySetting,
    window_decoration_setting:WindowDecorationSetting,
    window_fullscreen_setting:WindowFullscreenSetting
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

    pub const fn as_window_title(&self)->&WindowTitle{
        &self.window_title
    }

    pub const fn as_window_icons(&self)->&WindowIcons{
        &self.window_icons
    }

    pub const fn as_window_geometry(&self)->&WindowGeometry{
        &self.window_geometry
    }

    pub const fn as_window_visibility_setting(&self)->&WindowVisibilitySetting{
        &self.window_visibility_setting
    }

    pub const fn as_window_decoration_setting(&self)->&WindowDecorationSetting{
        &self.window_decoration_setting
    }

    pub const fn as_window_fullscreen_setting(&self)->&WindowFullscreenSetting{
        &self.window_fullscreen_setting
    }

    pub const fn as_window_title_mut(&mut self)->&mut WindowTitle{
        &mut self.window_title
    }

    pub const fn as_window_icons_mut(&mut self)->&mut WindowIcons{
        &mut self.window_icons
    }

    pub const fn as_window_geometry_mut(&mut self)->&mut WindowGeometry{
        &mut self.window_geometry
    }

    pub const fn as_window_visibility_setting_mut(&mut self)->&mut WindowVisibilitySetting{
        &mut self.window_visibility_setting
    }

    pub const fn as_window_decoration_setting_mut(&mut self)->&mut WindowDecorationSetting{
        &mut self.window_decoration_setting
    }

    pub const fn as_window_fullscreen_setting_mut(&mut self)->&mut WindowFullscreenSetting{
        &mut self.window_fullscreen_setting
    }

    pub fn get_window_title(&self)->WindowTitle{
        self.window_title.clone()
    }

    pub fn get_window_icons(&self)->WindowIcons{
        self.window_icons.clone()
    }

    pub const fn get_window_geometry(&self)->WindowGeometry{
        self.window_geometry
    }

    pub const fn get_window_visibility_setting(&self)->WindowVisibilitySetting{
        self.window_visibility_setting
    }

    pub const fn get_window_decoration_setting(&self)->WindowDecorationSetting{
        self.window_decoration_setting
    }

    pub const fn get_window_fullscreen_setting(&self)->WindowFullscreenSetting{
        self.window_fullscreen_setting
    }

    pub fn set_window_title(&mut self,window_title:WindowTitle)->&mut Self{
        self.window_title=window_title;
        self
    }

    pub fn set_window_icons(&mut self,window_icons:WindowIcons)->&mut Self{
        self.window_icons=window_icons;
        self
    }

    pub const fn set_window_geometry(&mut self,window_geometry:WindowGeometry)->&mut Self{
        self.window_geometry=window_geometry;
        self
    }

    pub const fn set_window_visibility_setting(&mut self,window_visibility_setting:WindowVisibilitySetting)->&mut Self{
        self.window_visibility_setting=window_visibility_setting;
        self
    }

    pub const fn set_window_decoration_setting(&mut self,window_decoration_setting:WindowDecorationSetting)->&mut Self{
        self.window_decoration_setting=window_decoration_setting;
        self
    }

    pub const fn set_window_fullscreen_setting(&mut self,window_fullscreen_setting:WindowFullscreenSetting)->&mut Self{
        self.window_fullscreen_setting=window_fullscreen_setting;
        self
    }
}