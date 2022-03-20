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

#![allow(dead_code)]

// pub type Matrix<T> = Vec<Vec<T>>;

use std::{
    ops::{AddAssign, Mul, Index, IndexMut},
    fmt::Display,
    convert::From,
};

#[derive(PartialEq, Clone)]
pub struct Matrix<T> {
    m: Vec<Vec<T>>
}

// -- [functions] ---------------------------------------------------------

impl<T: Default + Clone + Display> Matrix<T> {
    pub fn new(r: usize, c: usize) -> Self {
        let m = vec![vec![T::default(); c] ; r];

        Matrix {m}
    }

    pub fn print_matrix(&self) {
        let mrows = self.m.len();
        let mcols = self[0].len();

        for i in 0..mrows {
            for j in 0..mcols {
                print!("{} ", self[i][j]);
            }
            println!();
        }
    }
}

// impl Matrix<i32> {
//     pub fn new_projection2d() -> Matrix<i32> {
//         Matrix::from([[1, 0, 0],
//                       [0, 1, 0]])
//     }
// }

impl Matrix<f32> {
    pub fn new_projection2d() -> Matrix<f32> {
        Matrix::from([[1.0, 0.0, 0.0],
                      [0.0, 1.0, 0.0]])
    }

    pub fn new_rotation_z(angle: f32) -> Matrix<f32> {
        let c = angle.cos();
        let s = angle.sin();
        Matrix::from([[c, -s, 0.0],
                      [s,  c, 0.0],
                      [0.0, 0.0, 1.0]])
    }

    pub fn new_rotation_x(angle: f32) -> Matrix<f32> {
        let c = angle.cos();
        let s = angle.sin();
        Matrix::from([[1.0, 0.0, 0.0],
                      [0.0,   c,  -s],
                      [0.0,   s,   c]])
    }

    pub fn new_rotation_y(angle: f32) -> Matrix<f32> {
        let c = angle.cos();
        let s = angle.sin();
        Matrix::from([[  c, 0.0,  -s],
                      [0.0, 1.0, 0.0],
                      [  s, 0.0,   c]])
    }

    pub fn set_rotation_z(&mut self, angle: f32) {
        let c = angle.cos();
        let s = angle.sin();

        self[0] = [c,    -s, 0.0].into();
        self[1] = [s,     c, 0.0].into();
        self[2] = [0.0, 0.0, 1.0].into();
    }

    pub fn set_rotation_x(&mut self, angle: f32) {
        let c = angle.cos();
        let s = angle.sin();

        self[0] = [1.0, 0.0, 0.0].into();
        self[1] = [0.0,   c,  -s].into();
        self[2] = [0.0,   s,   c].into();
    }

    pub fn set_rotation_y(&mut self, angle: f32) {
        let c = angle.cos();
        let s = angle.sin();

        self[0] = [c,   0.0,  -s].into();
        self[1] = [0.0, 1.0, 0.0].into();
        self[2] = [s,   0.0,   c].into();
    }

    pub fn vecmult(&self, rhs: &Vec<f32>) -> Self {
        assert_eq!(self[0].len(), rhs.len());

        let arows = self.m.len();
        let acols = self[0].len();
        let _brows = rhs.len();
        let bcols = 1;
        let mut m = Matrix::new(arows, bcols);

        for i in 0..arows {
            for k in 0..bcols {
                let mut s = 0.0;
                for j in 0..acols {
                    s += self[i][j] * rhs[j];
                }
                m[i][k] = s;
            }
        }

        m
    }
}

// -- [From impls] --------------------------------------------------------
impl<T: Default + Clone + Display + Copy> From<[[T;3];3]> for Matrix<T>
{
    fn from(a: [[T;3];3]) -> Self {
        let mut m : Matrix::<T> = Matrix::new(3, 3);
        for r in 0..3 {
            for c in 0..3 {
                m[r].push(a[r][c]);
            }
        }

        m
    }
}

impl<T: Default + Clone + Display + Copy> From<[[T;3];2]> for Matrix<T>
{
    fn from(a: [[T;3];2]) -> Self {
        let mut m : Matrix::<T> = Matrix::new(2, 3);

        for r in 0..2 {
            for c in 0..3 {
                m[r][c]= a[r][c];
            }
        }

        // println!("From 2x3: m\n");
        // m.print_matrix();
        // println!(">-----------------------<");
        m
    }
}
// ------------------------------------------------------------------------

// -- [Operator []] -------------------------------------------------------
impl<T: Default + Clone> Index<usize> for Matrix<T>
{
    type Output = Vec<T>;

    fn index(&self, i: usize) -> &Self::Output {
        &self.m[i]
    }
}

impl<T: Default + Clone> IndexMut<usize> for Matrix<T>
{
    //type Output = Vec<T>;

    fn index_mut(&mut self, i: usize) -> &mut Self::Output {
        &mut self.m[i]
    }
}
// ------------------------------------------------------------------------

// -- [Operator *] --------------------------------------------------------
/// Matrix<T> * Matrix<T>
impl<T> Mul for &Matrix<T>
where T: Default + Clone + Copy + Mul<Output=T> + AddAssign + Display
{
    type Output = Matrix<T>;

    fn mul(self, rhs: &Matrix<T>) -> Self::Output {
        assert_eq!(self[0].len(), rhs.m.len());
        let arows = self.m.len();
        let acols = self[0].len();
        let _brows = rhs.m.len();
        let bcols = rhs[0].len();
        let mut m = Matrix::new(arows, bcols);

        for i in 0..arows {
            for k in 0..bcols {
                let mut s = T::default();
                for j in 0..acols {
                    s += self[i][j] * rhs[j][k];
                }
                m[i][k] = s;
            }
        }

        m
    }
}

/// &Matrix<T> * &Vec<T>
// impl<T> Mul<&Vec<T>> for &Matrix<T>
// where T: Default + Clone + Copy + Mul<Output=T> + AddAssign + Display
// {
//     type Output = Matrix<T>;

//     fn mul(self, rhs: &Vec<T>) -> Self::Output {
//         assert_eq!(self[0].len(), rhs.len());

//         let arows = self.m.len();
//         let acols = self[0].len();
//         let _brows = rhs.len();
//         let bcols = 1;

//         let mut m = Matrix::new(arows, bcols);

//         for i in 0..arows {
//             for k in 0..bcols {
//                 let mut s = T::default();
//                 for j in 0..acols {
//                     s += self[i][j] * rhs[j];
//                 }
//                 m[i][k] = s;
//             }
//         }

//         m
//     }
// }

impl<T> Mul<&[T]> for &Matrix<T>
where T: Default + Clone + Copy + Mul<Output=T> + AddAssign + Display
{
    type Output = Matrix<T>;

    fn mul(self, rhs: &[T]) -> Self::Output {
        assert_eq!(self[0].len(), rhs.len());

        let arows = self.m.len();
        let acols = self[0].len();
        let _brows = rhs.len();
        let bcols = 1;

        let mut m = Matrix::new(arows, bcols);

        for i in 0..arows {
            for k in 0..bcols {
                let mut s = T::default();
                for j in 0..acols {
                    s += self[i][j] * rhs[j];
                }
                m[i][k] = s;
            }
        }

        m
    }
}

// ------------------------------------------------------------------------

// -- [tests] -------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i32_matrix_creation() {
        let m : Matrix::<i32> = Matrix::new(2, 3);
        assert_eq!(m.m, [[0,0,0],[0,0,0]]);
    }

    #[test]
    fn f32_matrix_creation() {
        let m: Matrix<f32> = Matrix::new(2, 3);
        assert_eq!(m.m, [[0.0, 0.0, 0.0],[0.0, 0.0 , 0.0]]);
    }

    #[test]
    fn matrix_vec_mult() {
        let pm : Matrix<f32> = Matrix::<f32>::new_projection2d();
        let v = vec![1.2, 3.4, 2.8];

        // pm.print_matrix();
        // println!("-------");

        let r = pm * v;

        // cargo test -- --nocapture
        // println!("r[0]: {:?}", r[0]);
        // println!("r[1]: {:?}", r[1]);

        assert_eq!(r[0], [1.2]);
        assert_eq!(r[1], [3.4]);
    }

    #[test]
    fn matrix_mult() {
        let arrows = 2;
        let acols = 4;
        let brows = acols;
        let bcols = 3;
        let mut a: Matrix<i32> = Matrix::new(arrows, acols);
        let mut b: Matrix<i32> = Matrix::new(brows, bcols);

        for i in 0..arrows {
            for j in 0..acols {
                a[i][j] = i as i32 + j as i32;
            }
        }
        for i in 0..brows {
            for j in 0..bcols {
                b[i][j] = i as i32 + j as i32 + 2;
            }
        }

        // a.print_matrix();
        // println!("-------");
        // b.print_matrix();

        let r = a * b;

        // println!("-------");
        //r.print_matrix();

        assert_eq!(r.m.len(), 2);
        assert_eq!(r.m[0].len(), 3);

        assert_eq!(r[0], [26, 32, 38]);
        assert_eq!(r[1], [40, 50, 60]);
    }
}
