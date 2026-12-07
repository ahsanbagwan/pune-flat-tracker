package org.flattracker.api;

import static org.junit.jupiter.api.Assertions.assertEquals;

import org.junit.jupiter.api.Test;

class ProjectControllerTest {
    @Test
    void pageAndSizeAreClamped() {
        assertEquals(0, ProjectController.clampPage(-5));
        assertEquals(1, ProjectController.clampSize(0));
        assertEquals(100, ProjectController.clampSize(100000));
        assertEquals(20, ProjectController.clampSize(20));
    }
}
