// Appended to the pinned reference integrator by auswerten.py.
int main() {
    try {
        const Config cfg("reference.cfg");
        const Scene scene("scene.bin", 1);
        const V3 sun = cfg.sunDirection;
        std::vector<unsigned char> classes(size_t(cfg.width) * cfg.height);
        #pragma omp parallel for schedule(dynamic, 2)
        for (int y = 0; y < cfg.height; ++y) {
            Counters counters;
            for (int x = 0; x < cfg.width; ++x) {
                const double u = (x + 0.5) / cfg.width;
                const double v = (y + 0.5) / cfg.height;
                const V3 direction = norm(cfg.forward + cfg.right * ((2*u-1)*cfg.tanHalf*cfg.width/cfg.height)
                                          + cfg.actualUp * ((1-2*v)*cfg.tanHalf));
                Hit hit;
                if (!scene.intersect(cfg.camera, direction, hit, counters, RayKind::Primary))
                    continue;
                const Material& material = scene.mat(hit);
                auto& type = classes[size_t(y) * cfg.width + x];
                if (material.type == 2) {
                    type = 1;
                    continue;
                }
                const V3 normal = dot(direction, hit.ng) < 0 ? hit.ng : -hit.ng;
                if (dot(normal, sun) <= 0 || (material.type == 1 && material.transmission == 1)) {
                    type = 2;
                    continue;
                }
                const V3 transmission = scene.sunlightVisibility(offset(hit.point, hit.ng, sun), sun, counters);
                type = transmission.maxc() == 0 ? 3 : transmission.maxc() < 1 ? 4 : 5;
            }
        }
        std::ofstream output("klassen.raw", std::ios::binary);
        output.write(reinterpret_cast<const char*>(classes.data()), classes.size());
        return output ? 0 : 1;
    } catch (const std::exception& e) {
        std::cerr << e.what() << '\n';
        return 1;
    }
}
