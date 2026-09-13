#[cfg(test)]
mod tests {
    use apt_encoder::*;
    use image::{DynamicImage, GrayImage, Luma};

    #[test]
    fn test_sync_words_and_dimensions() {
        assert_eq!(SYNC_A_BITS.len(), 39);
        assert_eq!(SYNC_B_BITS.len(), 39);
        assert_eq!(SPACE_PIXELS_LEN, 47);
        assert_eq!(TELEMETRY_PIXELS_LEN, 45);
        assert_eq!(CHANNEL_WIDTH, 909);
        // 39 + 47 + 909 + 45 + 39 + 47 + 909 + 45 = 2080
        let total = SYNC_A_BITS.len() + SPACE_PIXELS_LEN + (CHANNEL_WIDTH as usize) + TELEMETRY_PIXELS_LEN
            + SYNC_B_BITS.len() + SPACE_PIXELS_LEN + (CHANNEL_WIDTH as usize) + TELEMETRY_PIXELS_LEN;
        assert_eq!(total, 2080);
        assert_eq!(total as u32, APT_IMAGE_WIDTH);
    }

    #[test]
    fn test_preprocess_and_crop() {
        let dummy_a = DynamicImage::ImageLuma8(GrayImage::new(500, 1000));
        let dummy_b = DynamicImage::ImageLuma8(GrayImage::new(1818, 1200));

        let mut pre_a = preprocess_image(&dummy_a, CHANNEL_WIDTH);
        let mut pre_b = preprocess_image(&dummy_b, CHANNEL_WIDTH);

        assert_eq!(pre_a.width(), 909);
        assert_eq!(pre_b.width(), 909);

        let min_h = crop_to_matching_height(&mut pre_a, &mut pre_b);
        assert_eq!(pre_a.height(), min_h);
        assert_eq!(pre_b.height(), min_h);
    }

    #[test]
    fn test_encoding_and_modulation() {
        let mut img_a = GrayImage::new(909, 20);
        let mut img_b = GrayImage::new(909, 20);

        for x in 0..909 {
            for y in 0..20 {
                img_a.put_pixel(x, y, Luma([100]));
                img_b.put_pixel(x, y, Luma([200]));
            }
        }

        let apt = encode_apt(&img_a, &img_b);
        assert_eq!(apt.width(), 2080);
        assert_eq!(apt.height(), 20);

        let samples = modulate_apt(&apt, 11025);
        let expected_samples = (11025.0 * (0.5 * 20.0)) as usize;
        assert_eq!(samples.len(), expected_samples);
    }

    #[test]
    fn test_fm_iq_modulation() {
        let audio_samples = vec![1000i16; 11025]; // 1 segundo de audio
        let iq = fm_modulate(&audio_samples, 11025, 288000, 17000.0);
        assert_eq!(iq.len(), 288000);

        for &(i, q) in &iq {
            let mag = (i * i + q * q).sqrt();
            assert!((mag - 1.0).abs() < 1e-3, "Magnitud de envolvente FM debe ser constante ~1.0");
        }
    }
}
