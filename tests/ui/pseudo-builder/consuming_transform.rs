// A plain `self -> Self` with nothing passed in sets nothing: it is a consuming
// transform, not a link in a builder chain.
impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn normalized(self) -> Self {
        let length = self.length();
        Self { x: self.x / length, y: self.y / length, z: self.z / length }
    }

    pub fn reversed(self) -> Self {
        Self { x: -self.x, y: -self.y, z: -self.z }
    }
}
