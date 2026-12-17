use crate::{GltfPipeline, GltfTexturingExtras, get_texture_data};
use image::RgbaImage;
use std::sync::Arc;
use voxquant_core::pipelines::pbr;

impl GltfPipeline for pbr::Pipeline {
    type MaterialExtras = GltfMaterialExtras;

    const USES_NORMALS: bool = true;

    fn create_vertex(
        pos: [f32; 3],
        normal: Option<[f32; 3]>,
        uv: Option<[f32; 2]>,
        color: Option<[u8; 4]>,
    ) -> pbr::Vertex {
        pbr::Vertex::new(pos, normal, uv, color)
    }

    fn fallback_material() -> (pbr::Material, GltfMaterialExtras) {
        (
            pbr::Material {
                texturing: None,
                metallic_roughness_texture: None,
                emissive_texture: None,
                alpha_threshold: None,
                base_color: [255, 255, 255, 255],
                metallic_factor: 1.0,
                roughness_factor: 1.0,
                emissive_factor: [0.0; 3],
            },
            GltfMaterialExtras {
                texturing: None,
                orm_texturing: None,
                emissive_texturing: None,
            },
        )
    }

    fn parse_material(
        mat: &gltf::Material,
        image_data: &[Arc<RgbaImage>],
    ) -> crate::Result<(pbr::Material, GltfMaterialExtras)> {
        let alpha_threshold = match mat.alpha_mode() {
            gltf::material::AlphaMode::Opaque => None,
            gltf::material::AlphaMode::Mask => {
                let cutoff = mat.alpha_cutoff().unwrap_or(0.5);
                Some((cutoff * 255.0) as u8)
            }
            gltf::material::AlphaMode::Blend => Some(250),
        };

        let pbr = mat.pbr_metallic_roughness();

        let emissive_factor = mat
            .emissive_factor()
            .map(|c| c * mat.emissive_strength().unwrap_or(1.0));

        let base_color = pbr.base_color_factor().map(|r| (r * 255.0) as u8);

        let metallic_factor = pbr.metallic_factor();
        let roughness_factor = pbr.roughness_factor();

        let albedo_info = pbr.base_color_texture().or_else(|| {
            mat.pbr_specular_glossiness()
                .and_then(|s| s.diffuse_texture())
        });

        let (texturing, texturing_extras) = if let Some(info) = albedo_info {
            let (tex, ext) = get_texture_data(&info, image_data)?;
            (Some(tex), Some(ext))
        } else {
            (None, None)
        };

        let (metallic_roughness_texture, orm_extras) =
            if let Some(info) = pbr.metallic_roughness_texture() {
                let (tex, ext) = get_texture_data(&info, image_data)?;
                (Some(tex), Some(ext))
            } else {
                (None, None)
            };

        let (emissive_texture, emissive_extras) =
            if let Some(info) = mat.emissive_texture() {
                let (tex, ext) = get_texture_data(&info, image_data)?;
                (Some(tex), Some(ext))
            } else {
                (None, None)
            };

        Ok((
            pbr::Material {
                texturing,
                metallic_roughness_texture,
                emissive_texture,
                alpha_threshold,
                base_color,
                metallic_factor,
                roughness_factor,
                emissive_factor,
            },
            GltfMaterialExtras {
                texturing: texturing_extras,
                orm_texturing: orm_extras,
                emissive_texturing: emissive_extras,
            },
        ))
    }

    fn get_uv_channel(extras: &Self::MaterialExtras) -> u32 {
        extras
            .texturing
            .as_ref()
            .or(extras.emissive_texturing.as_ref())
            .or(extras.orm_texturing.as_ref())
            .map_or(0, |tex| tex.tex_coord)
    }
}

pub struct GltfMaterialExtras {
    /// If the material has some [`texturing`](Material::texturing),
    /// this will contain the texturing extras
    texturing: Option<GltfTexturingExtras>,
    orm_texturing: Option<GltfTexturingExtras>,
    emissive_texturing: Option<GltfTexturingExtras>,
}
