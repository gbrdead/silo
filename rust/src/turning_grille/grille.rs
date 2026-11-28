use std::vec::Vec;



#[derive(Clone)]
pub struct Grille
{
    half_side_length: usize,
    holes: Vec<u8>
}

impl Grille
{
    #[inline]
    pub fn new(half_side_length: usize, ordinal: u64) -> Self
    {
        let mut ret: Self = Self
        {
            half_side_length: half_side_length,
            holes: vec![0; half_side_length * half_side_length]
        };
        
        let mut ord: u64 = ordinal;
        for i in ret.holes.iter_mut()
        {
            if ord == 0
            {
                break;
            }
            *i = (ord & 0b11) as u8;
            ord >>= 2;
        }
        
        ret
    }
    
    #[inline]
    pub fn increment(&mut self)
    {
        for i in self.holes.iter_mut()
        {
            if *i < 3
            {
                *i += 1;
                break;
            }
            *i = 0;
        }
    }

    #[inline]
    pub fn is_hole(&self, x: usize, y: usize, rotation: usize) -> bool
    {
        let side_length: usize = self.half_side_length * 2;

        let orig_x: usize;
        let orig_y: usize;
        match rotation
        {
            0 =>
            {
                orig_x = x;
                orig_y = y;
            }
            1 =>
            {
                orig_x = y;
                orig_y = side_length - 1 - x;
            }
            2 =>
            {
                orig_x = side_length - 1 - x;
                orig_y = side_length - 1 - y;
            }
            3 =>
            {
                orig_x = side_length - 1 - y;
                orig_y = x;
            }
            _ =>
            {
                panic!();
            }
        }
        
        let quadrant: u8;
        let hole_x: usize;
        let hole_y: usize;
        if orig_x < self.half_side_length
        {
            if orig_y < self.half_side_length
            {
                quadrant = 0;
                hole_x = orig_x;
                hole_y = orig_y;
            }
            else
            {
                quadrant = 3;
                hole_x = side_length - 1 - orig_y;
                hole_y = orig_x;
            }
        }
        else
        {
            if orig_y < self.half_side_length
            {
                quadrant = 1;
                hole_x = orig_y;
                hole_y = side_length - 1 - orig_x;
            }
            else
            {
                quadrant = 2;
                hole_x = side_length - 1 - orig_x;
                hole_y = side_length - 1 - orig_y;
            }
        }

        self.holes[hole_x * self.half_side_length + hole_y] == quadrant
    }   
}


pub struct GrilleInterval
{
    next: Grille,
    preincremented: bool,
    next_ordinal: u64,
    end: u64
}

impl GrilleInterval
{
    #[inline]
    pub fn new(half_side_length: usize, begin: u64, end: u64) -> Self
    {
        Self
        {
            next: Grille::new(half_side_length, begin),
            preincremented: true,
            next_ordinal: begin,
            end: end
        }
    }
    
    #[inline]
    pub fn clone_next(&mut self) -> Option<Grille>
    {
        if self.next_ordinal >= self.end
        {
            return None;
        }

        if !self.preincremented
        {
            self.next.increment();
        }

        let current: Grille = self.next.clone();

        self.next.increment();
        self.preincremented = true;

        self.next_ordinal += 1;
        Some(current)
    }
    
    #[inline]
    pub fn get_next(&mut self) -> Option<&Grille>
    {
        if self.next_ordinal >= self.end
        {
            return None;
        }

        if !self.preincremented
        {
            self.next.increment();
        }
        self.preincremented = false;

        self.next_ordinal += 1;
        Some(&self.next)
    }
}
