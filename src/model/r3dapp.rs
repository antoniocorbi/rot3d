// Copyright (C) 2022

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

// -- [Use std] -----------------------------------------------------------
use std::{rc::Rc, vec};
// -- [Use own] -----------------------------------------------------------
use crate::model::matrix;
// -- [Use others] --------------------------------------------------------
use eframe::egui;

/// Our app. data.
pub struct R3dApp {
    world: egui::Rect, // -- world coordinates
    pub(crate) points: Rc<Vec<Vec<f32>>>,
    projm: matrix::Matrix<f32>,
    rotm: matrix::Matrix<f32>,
    pub dv: bool,          // Draw vertices?
    pub perspective: bool, // Apply perspective?
    pub astep: f32,        // Angle step
    pub distance: f32,     // Camera distance
}

impl R3dApp {
    pub fn new(w: egui::Rect) -> Self {
        let world = w;
        let rotm = matrix::Matrix::<f32>::new_rotation_z(0.0);
        let projm = matrix::Matrix::<f32>::new_projection2d();
        let points: Rc<Vec<Vec<f32>>> = Rc::new(vec![
            vec![-0.5, -0.5, -0.5], // #0
            vec![0.5, -0.5, -0.5],  // #1
            vec![0.5, 0.5, -0.5],   // #2
            vec![-0.5, 0.5, -0.5],  // #3
            vec![-0.5, -0.5, 0.5],  // #4
            vec![0.5, -0.5, 0.5],   // #5
            vec![0.5, 0.5, 0.5],    // #6
            vec![-0.5, 0.5, 0.5],   // #7
        ]);
        let dv = true;
        let astep = 0.03;
        let distance = 2.0;
        let perspective = true;

        R3dApp {
            world,
            points,
            projm,
            rotm,
            dv,
            perspective,
            astep,
            distance,
        }
    }

    pub fn set_projection_value(&mut self, v: f32) {
        self.projm[0][0] = v;
        self.projm[1][1] = v;
    }

    pub fn world(&self) -> egui::Rect {
        self.world
    }

    // pub fn points(&mut self) -> &Vec<Vec<f32>> {
    //     &self.points
    // }

    pub fn project(&self, p: &[f32]) -> Vec<f32> {
        let m = &self.projm * p;
        let v: Vec<f32> = vec![m[0][0], m[1][0], 0.0];
        v
    }

    pub fn rotate_x(&mut self, a: f32, p: &[f32]) -> Vec<f32> {
        self.rotm.set_rotation_x(a);
        let m = &self.rotm * p;
        let v: Vec<f32> = vec![m[0][0], m[1][0], m[2][0]];
        v
    }

    pub fn rotate_y(&mut self, a: f32, p: &[f32]) -> Vec<f32> {
        self.rotm.set_rotation_y(a);
        let m = &self.rotm * p;
        let v: Vec<f32> = vec![m[0][0], m[1][0], m[2][0]];
        v
    }

    pub fn rotate_z(&mut self, a: f32, p: &[f32]) -> Vec<f32> {
        self.rotm.set_rotation_z(a);
        let m = &self.rotm * p;
        let v: Vec<f32> = vec![m[0][0], m[1][0], m[2][0]];
        v
    }
}
