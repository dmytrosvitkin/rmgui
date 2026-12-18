use std::sync::{RwLock,RwLockReadGuard,RwLockWriteGuard};

use crate::utils::{Size,Position,Title};

use super::{WindowTitle,WindowIcons,WindowGeometry,WindowSize,WindowPosition,WindowLevel,WindowVisibilitySetting,WindowDecorationSetting,WindowFullscreenSetting};
use super::{Window,WindowDataUnit,WindowError,WindowResult,window::{WINDOW_REGISTRY,WR_POISONED}};

#[derive(Clone)]
pub struct WindowConfig{
    window_title:WindowTitle,
    window_icons:WindowIcons,
    //
    window_geometry:WindowGeometry,
    //
    window_visibility_setting:WindowVisibilitySetting,
    window_decoration_setting:WindowDecorationSetting,
    window_fullscreen_setting:WindowFullscreenSetting
}

impl WindowConfig{
    pub const fn new(
        window_title:WindowTitle,
        window_icons:WindowIcons,
        //
        window_geometry:WindowGeometry,
        //
        window_visibility_setting:WindowVisibilitySetting,
        window_decoration_setting:WindowDecorationSetting,
        window_fullscreen_setting:WindowFullscreenSetting
    )
    ->Self
    {
        Self{
            window_title,
            window_icons,
            //
            window_geometry,
            //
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
            //
            WindowGeometry::new_default(),
            //
            WindowVisibilitySetting::new_default(),
            WindowDecorationSetting::new_default(),
            WindowFullscreenSetting::new_default()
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

impl Window{
    pub fn get_window_config(&self)->WindowResult<WindowConfig>{
        let window_index:usize=self.get_raw_window_id();
        //
        let window_config:WindowConfig;
        {
            let window_regitsry_read_guard:RwLockReadGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.read().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_regitsry_read_guard.get(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_regitsry_read_guard.len()})
            };
            //
            window_config=match window_data_unit.as_window_data(){
                Some(window_data)=>window_data.get_window_config(),
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(window_config)
    }

    pub fn set_window_config(&self,window_config:WindowConfig)->WindowResult<&Self>{
        let window_index:usize=self.get_raw_window_id();
        {
            let mut window_registry_write_guard:RwLockWriteGuard<'_,Vec<WindowDataUnit>>=WINDOW_REGISTRY.write().expect(WR_POISONED);
            //
            let Some(window_data_unit)=window_registry_write_guard.get_mut(window_index)else{
                return Err(WindowError::UnexpectedOutOfBounds{window_index,window_registry_len:window_registry_write_guard.len()})
            };
            //
            match window_data_unit.as_window_data_mut(){
                Some(window_data)=>{window_data.set_window_config(window_config);},
                None=>return Err(WindowError::DeletedWindow{window_id:window_index})
            }
        }
        Ok(self)
    }
}